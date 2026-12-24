# monodrive key

[Türkçe](README.tr.md)

A small, PIN-protected password manager that pops up in the bottom-right corner of the screen on a
hotkey. Built with Rust, eframe (glow) and SQLite. Runs on Linux and Windows.

## Features

- PIN unlock (a PIN is created on first launch; wrong attempts add an increasing delay)
- Named entries: name, username, password, notes
- Search, add, edit, delete
- Password generator (length, A-Z / a-z / 0-9 / symbols)
- Copy to clipboard: the clipboard is cleared automatically after 30 seconds
- Reveal: the password stays visible for 10 seconds, then is wiped from memory

## Download

Pre-built binaries for every version are on the
[Releases](../../releases) page:

| Platform | File |
|---|---|
| Linux x86_64 | `monodrive-key-<version>-linux-x86_64.tar.gz` |
| Windows x86_64 | `monodrive-key-<version>-windows-x86_64.zip` |

Each release also has a `SHA256SUMS.txt` file to verify the download:

```sh
sha256sum -c SHA256SUMS.txt --ignore-missing
```

## Security

- The key is derived from the PIN with **Argon2id** (64 MiB, 3 passes); the PIN is never stored.
- Passwords and notes are encrypted with **XChaCha20-Poly1305** using a random nonce per entry.
  Only the name and username are stored in plain text in the database (for search).
- Passwords are decrypted only when copied or revealed; the key and decrypted values are wiped from
  memory with `zeroize`. The key is dropped when the window closes or the vault is locked.

Database location:

| Platform | Path |
|---|---|
| Linux | `~/.local/share/monodrive-key/vault.db` |
| Windows | `%APPDATA%\monodrive-key\data\vault.db` |

> If you forget your PIN, the data cannot be recovered. To back up, just copy `vault.db`.

Found a vulnerability? Please read [SECURITY.md](SECURITY.md) before opening a public issue.

## Building

Requires a recent stable Rust toolchain.

```sh
cargo build --release
```

Output: `target/release/monodrive-key` (`monodrive-key.exe` on Windows). SQLite is bundled into the
binary, no extra DLLs are needed.

On Linux the build needs the Wayland and xkbcommon headers, e.g. on Debian/Ubuntu:

```sh
sudo apt install pkg-config libwayland-dev libxkbcommon-dev
```

## Installation and hotkey

The app does not run in the background; it starts each time you press the hotkey. Pressing it again
while open closes it. Clicking outside the window or pressing `Esc` also closes it.

### Linux (GNOME)

```sh
install -Dm755 target/release/monodrive-key ~/.local/bin/monodrive-key
```

Settings → Keyboard → Keyboard Shortcuts → Custom Shortcuts → **+**
- Name: `monodrive key`
- Command: `/home/<user>/.local/bin/monodrive-key`
- Shortcut: e.g. `Super+K`

In a Wayland session the app runs through XWayland so the window can be placed in the bottom-right
corner.

### Windows

1. Put `monodrive-key.exe` in a permanent folder (e.g. `C:\Tools\monodrive-key\`).
2. Right-click the exe → **Create shortcut** and move the shortcut to
   `%APPDATA%\Microsoft\Windows\Start Menu\Programs`.
3. Right-click the shortcut → **Properties** → click the **Shortcut key** field and press e.g.
   `Ctrl+Alt+K`.

## Keyboard

| Key | Action |
|---|---|
| `Enter` (in search) | Copy the first result's password |
| `Ctrl+N` | New entry |
| `Ctrl+S` | Save (in the form) |
| `Ctrl+L` | Lock |
| `Esc` | Back from the form / close the window |

## Logo

Replace `assets/logo.png` (UI and window icon) and `assets/logo.ico` (Windows exe icon) with your
own and rebuild. 256×256 is enough for the PNG.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Release steps are in [RELEASING.md](RELEASING.md).

## License

[MIT](LICENSE)
