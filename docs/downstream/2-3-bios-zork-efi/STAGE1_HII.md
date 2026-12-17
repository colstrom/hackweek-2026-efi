# Stage 1 Design: Native UEFI HII & `FormBrowser2`

Stage 1 uses genuine UEFI Human Interface Infrastructure (HII) protocols so the initial experience is rendered entirely by the firmware's native `SetupBrowserDxe` driver.

## 1. Protocol Pipeline

1. **`EFI_HII_DATABASE_PROTOCOL` (`uefi::proto::hii::database::HiiDatabase`):**
   - Opened non-exclusively via `OpenProtocolAttributes::GetProtocol` (firmware drivers keep this protocol open, so exclusive open fails with `ACCESS_DENIED`).
   - Registers our binary `EFI_HII_PACKAGE_LIST` via `new_package_list(pkg_list, Some(driver_handle))`.
2. **`EFI_HII_CONFIG_ACCESS_PROTOCOL`:**
   - Installed on `driver_handle` before registering the package list so `SetupBrowserDxe` can route form reads, writes, and interactive callbacks to Rust code.
3. **`EFI_FORM_BROWSER2_PROTOCOL` (`uefi::raw::protocol::hii::form_browser::FormBrowser2Protocol`):**
   - Invoked via `(fb.send_form)(&*fb, &hii_handle, 1, &FORMSET_GUID, 1, ptr::null(), &mut action_request)`.
   - Blocks inside the firmware's UI loop until the user presses `ESC` or our callback sets `*action_request = BrowserActionRequest::EXIT`.

## 2. Binary HII Package Layout (`ifr_builder.rs`)

Because EDK2's `VfrCompile` is an external C build tool, `ifr_builder.rs` constructs the `EFI_HII_PACKAGE_LIST` directly in Rust as a byte buffer (`Vec<u8>`):

- **Package List Header (20 bytes):** `PackageListGuid` (`FORMSET_GUID`) + `PackageLength` (`u32`).
- **Package 1 — `EFI_HII_PACKAGE_STRINGS` (Type `0x04`):**
  - `en-US` UCS-2 string table (`EFI_HII_SIBT_STRING_UCS2`, opcode `0x14`).
  - **Dynamic Meta-Patching:** Before registering the package list, `ifr_builder.rs` inspects `state.meta`. If `run_count > 0` or specific `historical_flags` are set, strings like `CPU Temp` or `ACPI Suspend Type` are swapped for unsettling variants (*"ACPI Suspend Type [YOU TRIED THIS BEFORE]"*).
- **Package 2 — `EFI_HII_PACKAGE_FORMS` (Type `0x02`):**
  - `EFI_IFR_FORM_SET` (`0x0E`) with `CLASS_GUID_SETUP` (`93039971-8545-4b04-b45e-32eb8326040e`).
  - `EFI_IFR_VARSTORE` (`0x24`) sized to `core::mem::size_of::<StoryState>()` so native IFR widgets read/write fields directly at struct byte offsets.
  - `EFI_IFR_FORM` (`0x01`) pages:
    - `FormId = 1`: **Main** (System Date/Time lies, SATA Port 0 anomalies, CPU Temp).
    - `FormId = 2`: **Advanced** (`Enable Legacy Floppy`, `ACPI Configuration`, `IRQ 13` status).
    - `FormId = 3`: **Chipset** (`Overclock Northbridge`, memory timings).
    - `FormId = 4`: **Boot** (`Halt On Error`, Boot Device Priority).
    - `FormId = 5`: **Diagnostics** (Wrapped in `EFI_IFR_SUPPRESS_IF` checking `surface.sanity < 70`—appears natively inside the firmware browser as sanity drops).
- **Package 3 — `EFI_HII_PACKAGE_END` (Type `0xDF`):** 4-byte terminator (`[0x04, 0x00, 0x00, 0xDF]`).

## 3. `ConfigAccess` & The Breakout Hook (`config_access.rs`)

Every interactive IFR question (`CHECKBOX`, `ONE_OF`, `NUMERIC`, `ACTION`) includes `EFI_IFR_FLAG_CALLBACK` (`0x04`) and a unique `QuestionId`.

### Callback Flow
1. User toggles a setting in `SetupBrowserDxe`.
2. Firmware calls `ConfigAccess::Callback(this, action, question_id, type, value, action_request)`.
3. On `EFI_BROWSER_ACTION_CHANGED`:
   - `Callback` updates the corresponding field in `StoryState` and runs `lib.rs::evaluate_stage1_event(&mut state, question_id)`.
   - If the player remains in Stage 1, `SetupBrowserDxe` automatically re-evaluates `SUPPRESS_IF` / `GRAY_OUT_IF` expressions on redraw.
   - **Breakout Trigger:** When `evaluate_stage1_event` transitions `state.containment.stage` to `Stage::CustomTui` (and sets `transition_mode` to `Seamless` or `Hijack`), `Callback` writes:
     ```rust
     *action_request = BrowserActionRequest::EXIT;
     ```
4. `FormBrowser2::SendForm()` immediately unwinds and returns `Status::SUCCESS` to `main.rs`, which cleans up `remove_package_list(hii_handle)` and launches Stage 2.
