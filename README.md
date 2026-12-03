# yocto-sergiu

A minimal Yocto (Scarthgap) image for `qemuarm64` with a custom layer,
`meta-sergiu`, that adds a small Rust service.

`edge-heartbeat` runs under systemd and logs one JSON line every 10 seconds
with uptime, load, available memory and CPU temperature (when the board
exposes a thermal zone):

```
edge-heartbeat[199]: {"host":"qemuarm64","uptime_s":65,"load_1m":0.03,"mem_available_kb":167096,"cpu_temp_mc":null}
```

## Build and run

```bash
kas-container build kas/qemu.yml:kas/dev.yml
kas-container shell kas/qemu.yml:kas/dev.yml -c 'runqemu tmp/deploy/images/qemuarm64/edge-image-qemuarm64.rootfs.qemuboot.conf nographic slirp'
```

Log in as root (no password, `kas/dev.yml` only), then:

```bash
journalctl -u edge-heartbeat -f
```

`kas/rpi.yml` is a Raspberry Pi 4 config; not built or tested yet.
