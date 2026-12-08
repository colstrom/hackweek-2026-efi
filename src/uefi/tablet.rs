// src/uefi/tablet.rs

use alloc::boxed::Box;
use core::ffi::c_void;
use core::pin::Pin;
use core::sync::atomic::AtomicU64;
use core::sync::atomic::Ordering;

use hackweek_2026_efi::input::Buttons;
use hackweek_2026_efi::input::PointerEvent;
use uefi::Handle;
use uefi::Status;
use uefi::boot;
use uefi::boot::OpenProtocolParams;
use uefi::boot::ScopedProtocol;
use uefi::proto::console::text::Input;
use uefi::proto::usb::io::UsbIo;
use uefi_raw::protocol::usb::UsbTransferStatus;
use uefi_raw::protocol::usb::io::UsbIoProtocol;

/// Asynchronous xHCI interrupt-IN driver for QEMU's USB HID absolute tablet.
pub(crate) struct UsbTablet {
    usb: ScopedProtocol<UsbIo>,
    mailbox: Pin<Box<AtomicU64>>,
    ep_addr: u8,
    max_pkt: usize,
    interval: usize,
}

impl UsbTablet {
    /// Discover and claim QEMU's USB HID tablet (`0x03/0x00/0x00`) without touching `Input` (`usb-kbd`).
    pub(crate) fn claim() -> Option<Self> {
        boot::find_handles::<UsbIo>().ok()?.into_iter().find_map(Self::try_claim_handle)
    }

    #[allow(unsafe_code)]
    fn try_claim_handle(handle: Handle) -> Option<Self> {
        let params = OpenProtocolParams {
            handle,
            agent: boot::image_handle(),
            controller: None,
        };
        if boot::test_protocol::<Input>(params) == Ok(true) {
            return None;
        }

        let mut usb = boot::open_protocol_exclusive::<UsbIo>(handle).ok()?;
        let dev = usb.device_descriptor().ok()?;
        let iface = usb.interface_descriptor().ok()?;

        if iface.interface_class != 0x03 || iface.interface_subclass != 0x00 || iface.interface_protocol != 0x00 || iface.num_endpoints == 0
        {
            return None;
        }

        let ep = usb.endpoint_descriptor(0).ok()?;
        let vid = dev.id_vendor;
        let pid = dev.id_product;
        let ep_addr = ep.endpoint_address;
        let max_pkt = ep.max_packet_size as usize;
        let interval = (ep.interval as usize).max(4);
        let mailbox = Box::pin(AtomicU64::new(0));
        let context: *mut c_void = (&*mailbox as *const AtomicU64 as *mut AtomicU64).cast();

        // SAFETY: `UsbIo` is `#[repr(transparent)]` over `UsbIoProtocol`, and `mailbox` stays pinned until `Drop`.
        let raw_usb: *mut UsbIoProtocol = (&mut *usb as *mut UsbIo).cast();
        let status = unsafe {
            ((*raw_usb).async_interrupt_transfer)(raw_usb, ep_addr, true.into(), interval, max_pkt, Some(tablet_irq_callback), context)
        };

        if status != Status::SUCCESS {
            log::warn!("async_interrupt_transfer failed: {:?}", status);
            return None;
        }

        log::info!(
            "Claimed USB HID tablet vid={:#06x} pid={:#06x} ep={:#04x} max_pkt={} interval={}ms",
            vid,
            pid,
            ep_addr,
            max_pkt,
            interval,
        );
        Some(Self {
            usb,
            mailbox,
            ep_addr,
            max_pkt,
            interval,
        })
    }

    /// Returns `Some(PointerEvent::Absolute)` if a new HID packet arrived since the last poll.
    pub(crate) fn poll(&self) -> Option<PointerEvent> {
        let raw = self.mailbox.load(Ordering::Acquire);
        if (raw >> 63) == 0 {
            return None;
        }
        let cleared = raw & !(1u64 << 63);
        let _ = self.mailbox.compare_exchange(raw, cleared, Ordering::AcqRel, Ordering::Acquire);

        Some(PointerEvent::Absolute {
            x: (raw & 0xFFFF) as u16,
            y: ((raw >> 16) & 0xFFFF) as u16,
            buttons: Buttons(((raw >> 32) & 0xFF) as u8),
            wheel: ((raw >> 40) & 0xFF) as u8 as i8,
        })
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
    context: *const c_void,
    status: UsbTransferStatus,
) -> Status {
    if status != UsbTransferStatus::SUCCESS || data.is_null() || context.is_null() || data_length < 5 {
        return Status::SUCCESS;
    }

    // SAFETY: `XhciDxe` guarantees valid `data` slice and `context` points to `UsbTablet::mailbox`.
    let bytes = unsafe { core::slice::from_raw_parts(data.cast::<u8>(), data_length) };
    let mailbox = unsafe { &*context.cast::<AtomicU64>() };

    let buttons = bytes[0] as u64;
    let x = u16::from_le_bytes([bytes[1], bytes[2]]) as u64;
    let y = u16::from_le_bytes([bytes[3], bytes[4]]) as u64;
    let wheel = if data_length >= 6 { bytes[5] as u64 } else { 0 };

    let packed = x | (y << 16) | (buttons << 32) | (wheel << 40) | (1u64 << 63);
    mailbox.store(packed, Ordering::Release);

    Status::SUCCESS
}
