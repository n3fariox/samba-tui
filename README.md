# samba-tui

A simple terminal user interface for managing Samba.
This is largely designed for small home environments where you want to set up some simple shares without stress.

![Screenshot](docs/samba-tui1.png)

## Features

- **Shares** — create, edit, and delete Samba shares; configure path, read-only, browseable, guest access, file masks, and comments; choose which users can access each share
- **Users** — add, remove, and set passwords for Samba users; manages system users automatically
- **Global settings** — view and edit parameters in the `[global]` config section (workgroup, logging, etc.)

Changes are applied via `net conf`, `pdbedit`, and `smbpasswd`. Requires root.
