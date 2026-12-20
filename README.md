# pkg-btw

A small source-based package manager for Linux. The `btw` command builds packages from ports and installs them onto the system.

## Requirements

- Rust (edition 2024)
- `curl`, `tar`, and `sh`
- A ports tree at `/usr/ports/<package>/Pkgfile`

Each `Pkgfile` is a shell script that sets `name`, `version`, `source`, and `depends`, and defines a `build` function. During the build, `$SRC` is the extracted source directory and `$PKG` is the staging directory.

## Build

```sh
cargo build --release
```

The binary is `target/release/btw`.

## Usage

`install` and `remove` request elevated privileges.

```sh
btw install hello
btw remove hello
btw list
```

## Layout

| Path | Purpose |
| --- | --- |
| `/usr/ports` | Ports tree |
| `/tmp/btw` | Build work directory |
| `/var/lib/btw` | Installed package file lists |
