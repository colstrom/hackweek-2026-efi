// src/tablet.rs

mod pointer_state;

use core::ffi::c_void;
use core::sync::atomic::AtomicU64;
use core::sync::atomic::Ordering;

pub(crate) use pointer_state::PointerState;
use uefi::Status;
use uefi::boot;
use uefi::boot::OpenProtocolParams;
use uefi::boot::ScopedProtocol;
use uefi::proto::console::text::Input;
use uefi::proto::usb::io::UsbIo;
use uefi_raw::protocol::usb::UsbTransferStatus;
use uefi_raw::protocol::usb::io::UsbIoProtocol;

/// Packed tablet state:
/// bits  0..16: x (0..=32767)
/// bits 16..32: y (0..=32767)
/// bits 32..40: buttons bitmask (0x01=Left, 0x02=Right, 0x04=Middle)
/// bits 40..48: wheel (i8 as u8)
/// bit  63:     updated flag (1 = new packet arrived since last read)
static TABLET_STATE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TabletReport {
    pub(crate) x: u16,
    pub(crate) y: u16,
    pub(crate) buttons: u8,
    pub(crate) wheel: i8,
}

pub(crate) struct UsbTablet {
    usb: ScopedProtocol<UsbIo>,
    ep_addr: u8,
    max_pkt: usize,
    interval: usize,
}

impl UsbTablet {
    /// Discover and claim QEMU's USB HID tablet (`0x03/0x00/0x00`) without touching `Input` (`usb-kbd`).
    #[allow(unsafe_code)]
    pub(crate) fn claim() -> Option<Self> {
        let usb_handles = boot::find_handles::<UsbIo>().ok()?;
        for handle in usb_handles {
            let params = OpenProtocolParams {
                handle,
                agent: boot::image_handle(),
                controller: None,
            };
            if boot::test_protocol::<Input>(params) == Ok(true) {
                continue;
            }

            let Ok(mut usb) = boot::open_protocol_exclusive::<UsbIo>(handle) else {
                continue;
            };
            let (Ok(dev), Ok(iface)) = (usb.device_descriptor(), usb.interface_descriptor()) else {
                continue;
            };

            if iface.interface_class == 0x03
                && iface.interface_subclass == 0x00
                && iface.interface_protocol == 0x00
                && iface.num_endpoints > 0
            {
                if let Ok(ep) = usb.endpoint_descriptor(0) {
                    let vid = dev.id_vendor;
                    let pid = dev.id_product;
                    let ep_addr = ep.endpoint_address;
                    let max_pkt = ep.max_packet_size as usize;
                    let interval = (ep.interval as usize).max(4);

                    // SAFETY: `UsbIo` is `#[repr(transparent)]` over `UsbIoProtocol`.
                    let raw_usb: *mut UsbIoProtocol = (&mut *usb as *mut UsbIo).cast();
                    let status = unsafe {
                        ((*raw_usb).async_interrupt_transfer)(
                            raw_usb,
                            ep_addr,
                            true.into(),
                            interval,
                            max_pkt,
                            Some(tablet_irq_callback),
                            core::ptr::null_mut(),
                        )
                    };

                    if status == Status::SUCCESS {
                        log::info!(
                            "Claimed USB HID tablet vid={:#06x} pid={:#06x} ep={:#04x} max_pkt={} interval={}ms",
                            vid,
                            pid,
                            ep_addr,
                            max_pkt,
                            interval,
                        );
                        return Some(Self {
                            usb,
                            ep_addr,
                            max_pkt,
                            interval,
                        });
                    } else {
                        log::warn!("async_interrupt_transfer failed: {:?}", status);
                    }
                }
            }
        }
        None
    }

    /// Returns `Some(TabletReport)` if a new HID packet arrived since the last poll.
    pub(crate) fn poll(&self) -> Option<TabletReport> {
        let raw = TABLET_STATE.load(Ordering::Acquire);
        if (raw >> 63) == 0 {
            return None;
        }
        let cleared = raw & !(1u64 << 63);
        let _ = TABLET_STATE.compare_exchange(raw, cleared, Ordering::AcqRel, Ordering::Acquire);

        Some(TabletReport {
            x: (raw & 0xFFFF) as u16,
            y: ((raw >> 16) & 0xFFFF) as u16,
            buttons: ((raw >> 32) & 0xFF) as u8,
            wheel: ((raw >> 40) & 0xFF) as u8 as i8,
        })
    }

    /// Drains any new HID report into `state`, returning `true` if the pointer moved, clicked, or scrolled.
    pub(crate) fn update(&self, state: &mut PointerState, width: usize, height: usize) -> bool {
        state.left_clicked = false;
        state.right_clicked = false;
        state.wheel_delta = 0;

        let Some(report) = self.poll() else {
            return false;
        };

        let left = (report.buttons & 0x01) != 0;
        let right = (report.buttons & 0x02) != 0;
        let middle = (report.buttons & 0x04) != 0;

        state.left_clicked = left && !state.left_down;
        state.right_clicked = right && !state.right_down;
        state.left_down = left;
        state.right_down = right;
        state.middle_down = middle;
        state.wheel_delta = report.wheel as i32;

        state.visible = true;
        state.raw_x = report.x;
        state.raw_y = report.y;
        state.rescale(width, height);

        true
    }
}

impl Drop for UsbTablet {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        let raw_usb: *mut UsbIoProtocol = (&mut *self.usb as *mut UsbIo).cast();
        let _ = unsafe {
            ((*raw_usb).async_interrupt_transfer)(
                raw_usb,
                self.ep_addr,
                false.into(),
                self.interval,
                self.max_pkt,
                None,
                core::ptr::null_mut(),
            )
        };
    }
}

#[allow(unsafe_code)]
unsafe extern "efiapi" fn tablet_irq_callback(
    data: *const c_void,
    data_length: usize,
    _context: *const c_void,
    status: UsbTransferStatus,
) -> Status {
    if status != UsbTransferStatus::SUCCESS || data.is_null() || data_length < 5 {
        return Status::SUCCESS;
    }

    // SAFETY: `XhciDxe` guarantees `data` points to `data_length` valid bytes for the duration of the callback.
    let bytes = unsafe { core::slice::from_raw_parts(data.cast::<u8>(), data_length) };
    let buttons = bytes[0] as u64;
    let x = u16::from_le_bytes([bytes[1], bytes[2]]) as u64;
    let y = u16::from_le_bytes([bytes[3], bytes[4]]) as u64;
    let wheel = if data_length >= 6 { bytes[5] as u64 } else { 0 };

    let packed = x | (y << 16) | (buttons << 32) | (wheel << 40) | (1u64 << 63);
    TABLET_STATE.store(packed, Ordering::Release);

    Status::SUCCESS
}
