## install

### linux / macos (reap)

```sh
reap install github.com/khimaros/aimbot
```

### manual

download the archive for your platform from the assets below, verify checksums, and extract:

```sh
sha256sum -c SHA256SUMS --ignore-missing
tar -xzf aimbot-<version>-<target>.tar.gz
```

## quick start

```sh
aimbot --version
aimbot --limit 10
aimbot --ram 24 --reserve 2 --ctx 32768
aimbot data update
```
