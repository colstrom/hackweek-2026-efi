# efi-driver-hijack

A bare-metal (`#![no_std]`, `#![no_main]`) **hot-plug UEFI Driver Model (`EFI_DRIVER_BINDING_PROTOCOL`) laboratory** written in Rust that registers a **custom UEFI Bus/Device Driver** (`Supported`, `Start`, `Stop`) into Boot Services—dynamically intercepting, wrapping, or "Possessing" live QEMU hardware handles (`UsbIo`, `BlockIo`, `SimpleTextOutput`) via `DisconnectController` / `ConnectController` at runtime!

## Concept & Vibes

The true architectural heart of UEFI is the **EFI Driver Model** (`EFI_DRIVER_BINDING_PROTOCOL`), where drivers compete by `Version` priority to bind onto hardware controller handles (`Start`) and cleanly release them (`Stop`). `efi-driver-hijack` turns UEFI's handle-and-protocol database into an interactive **"Handle Graph & Driver Possession" sandbox** on GOP: visualize every `EFI_HANDLE` and attached protocol GUID as a live node-and-edge graph, click any device handle (`usb-kbd`, `virtio-blk`, `ConOut`) with `usb-tablet` to `DisconnectController` EDK2's built-in driver, bind your own custom Rust `DriverBinding` interceptor onto it (e.g., an input-macro recorder or XOR-scrambling block filter), and hand it back cleanly!

### Design Rules & Anti-Goals
- **Clean `DriverBinding::stop` hygiene:** Every custom driver you bind must implement `Stop` cleanly so disconnecting your toy restores normal EDK2 drivers without wedging the VM.
- **Anti-goals:** Avoid disconnecting the active `GraphicsOutput` handle while rendering GOP frames unless immediately rebinding it.

## Key Features

- **Live UEFI Handle & Protocol Graph (`BootServices::locate_handle_buffer` + `protocols_per_handle`):** Enumerates all handles and open-protocol parent/child relationships (`OpenProtocolInformation`), laying them out as an interactive force/layered graph on GOP.
- **Interactive `DriverBinding` Interceptor (`Supported` / `Start` / `Stop`):** Registers a genuine Rust `EFI_DRIVER_BINDING_PROTOCOL` instance (`Version = 0xFFFF_0000`) that can claim a target handle on demand and wrap its protocol calls with live telemetry counters.
- **Protocol GUID Dictionary (`lib.rs`):** Built-in `const` lookup table translating 60+ well-known UEFI protocol GUIDs into human-readable names (`SimpleTextIn`, `UsbIo`, `BlockIo`, `PciIo`, `LoadedImage`).

## Design & Architecture Notes

- **Upstream Shell Pressure-Test (`fb-ui` / `efi-shell`):** Gives `efi-shell` a universal `HandleDatabase` introspection helper and `fb-ui` a reusable node-graph layout/renderer (directly applicable to `backplane-efi` and `acpi-xray-efi`!).
