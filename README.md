# pkg-btw

A small source-based package manager for Linux. The `btw` command builds packages from ports and installs them onto the system.

## Requirements

- Rust (edition 2024)
- `bash`, `curl`, `tar`, `rm`, and `mkdir`
- A ports tree at `/usr/ports/<package>/Pkgfile`

## Pkgfile

A `Pkgfile` is a shell script that describes one package: its name and version, where to download the source, and how to build it. `btw` sources the file with `bash`, reads the variables, downloads and extracts the archive, then runs the `build` function.

Each port lives in its own directory under the ports tree. The directory name is the package name you pass to `btw`:

```
/usr/ports/hello/Pkgfile
```

`btw install hello` loads `/usr/ports/hello/Pkgfile`. The `name` variable should match that directory name.

A `Pkgfile` looks like this:

```sh
name=hello
version=2.12.1
release=1
source=(https://ftpmirror.gnu.org/gnu/$name/$name-$version.tar.gz)
depends=

build() {
	cd $name-$version
	./configure --prefix=/usr
	make
	make DESTDIR=$PKG install
}
```

| Field | Meaning |
| --- | --- |
| `name` | Package name |
| `version` | Upstream version |
| `source` | URL of the source archive. Write it as a one-element array, as in the example |
| `depends` | Other package names this port needs. Recorded on the `Pkgfile`; install the listed packages yourself |
| `build` | Shell function that compiles the package and stages files for install |

`release` is optional metadata. `btw` does not read it.

During `build`, the working directory is `$SRC`, the directory that holds the downloaded archive and the extracted source. `$PKG` is an empty staging directory. Install files under `$PKG` with the same layout they should have on the system, for example `$PKG/usr/bin/hello`. After `build` returns, `btw` copies that tree onto `/`.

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
