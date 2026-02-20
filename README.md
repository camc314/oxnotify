# oxnotify

`oxnotify` is a macOS-focused CLI wrapper around `notify-rust` for notifications plus native blocking dialogs.

## Build

```bash
cargo build
swiftc helper/dialog-helper.swift -o helper/dialog-helper
```

`dialog` uses the helper binary at `helper/dialog-helper` by default. Override with:

```bash
export OXNOTIFY_DIALOG_HELPER=/path/to/dialog-helper
```

## Commands

### Send notification

```bash
oxnotify send --summary "Build finished" --body "All tests passed"
```

### Show dialog

```bash
oxnotify dialog --message "Deploy to production?" --primary-button "Deploy" --secondary-button "Cancel"
```

### Dialog JSON output

```bash
oxnotify dialog --message "Deploy now?" --json
```

## Exit codes

- `0`: success
- `1`: internal/helper/serialization error
- `2`: validation/argument error
- `3`: notify backend error
- `4`: dialog cancelled
