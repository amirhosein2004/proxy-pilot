# Transparent Proxy for Docker Containers (Linux Only)

Use this guide if you run **Dockerized projects on a Linux server** and want filtered domains (like `api.telegram.org`) to route through Xray **automatically** — without changing application code or setting `HTTP_PROXY` / `HTTPS_PROXY` inside containers.

## At a Glance

| What | Behavior |
| --- | --- |
| **Whitelisted domains** (`routing.whitelist_domains`) | Automatically routed through Xray |
| **All other traffic** (e.g. TSETMC, Codal, Postgres, Redis, SSH) | **100% direct** — never touches Xray (keeps working even if Xray stops) |
| **Docker projects** | Zero changes to `Dockerfile`, `docker-compose.yml`, or app code |
| **Supported OS** | **Linux only** (uses `nftables`, `TPROXY`, and `dnsmasq`) |

> **Using Windows or macOS?** This feature is **Linux-only**. Keep `routing.transparent.enabled: false` on Windows/macOS and use explicit proxy settings (`HTTP_PROXY` / `HTTPS_PROXY`) or a TUN client instead.

---

## How It Works (Simple)

1. **`dnsmasq` (local DNS):** Only listens on loopback and Docker bridges (never public internet).
   - Normal domains -> resolved directly as usual.
   - Whitelisted domains -> resolved safely through Xray (`127.0.0.1:1053`) to bypass ISP DNS poisoning, and their real IPs are added to the `nftables` set `@proxy_v4`.
2. **`nftables` + `TPROXY`:** Only intercepts Docker traffic destined for IPs inside `@proxy_v4` and forwards it to Xray (`127.0.0.1:12345`).
3. **Single Source of Truth:** Add or remove domains only in `routing.whitelist_domains` inside `/etc/proxy-pilot/config.yaml`. `proxy-pilot` automatically syncs both Xray and `dnsmasq`.

---

## One-Time Server Setup (Ubuntu / Debian)

### Step 1: Install `nftables` and `dnsmasq`
Requires `dnsmasq >= 2.87` (for `nftset=` support).

```bash
sudo apt-get update && sudo apt-get install -y nftables dnsmasq
dnsmasq --version | head -n 1
```

### Step 2: Configure `dnsmasq` (Internal Interfaces Only)
Find your public network interface name (e.g. `eth0`, `ens3`):

```bash
ip route show default
```

Create `/etc/dnsmasq.d/00-proxy-pilot-base.conf` (replace `eth0` with your public interface):

```ini
# /etc/dnsmasq.d/00-proxy-pilot-base.conf
bind-dynamic
interface=lo
interface=docker0
interface=br-*
except-interface=eth0
no-resolv
server=1.1.1.1
server=8.8.8.8
```

> **Note (`systemd-resolved`):** If port `53` on `127.0.0.53` is already used by `systemd-resolved`, leave it alone — just remove `interface=lo` above and add `listen-address=172.17.0.1` instead.

If UFW is active, allow DNS access from Docker's private subnet range. This rule limits access to those source addresses, keeping port `53` closed to the public internet.

```bash
sudo ufw allow from 172.16.0.0/12 to any port 53
```

### Step 3: Point Docker to Local DNS
Edit `/etc/docker/daemon.json` (use your `docker0` IP, usually `172.17.0.1`):

```json
{
  "dns": ["172.17.0.1"]
}
```

Reload Docker:

```bash
sudo systemctl reload-or-restart docker
```

### Step 4: Install the `nftables` Script & Service
If you cloned this repo on the server:

```bash
sudo install -m 0755 scripts/transparent-proxy.sh /usr/local/bin/proxy-pilot-tproxy
sudo install -m 0644 deploy/proxy-pilot-tproxy.service /etc/systemd/system/proxy-pilot-tproxy.service
sudo systemctl daemon-reload
sudo systemctl enable --now proxy-pilot-tproxy
```

Or download directly from GitHub:

```bash
sudo curl -fsSL -o /usr/local/bin/proxy-pilot-tproxy \
  https://raw.githubusercontent.com/amirhosein2004/proxy-pilot/main/scripts/transparent-proxy.sh
sudo chmod 0755 /usr/local/bin/proxy-pilot-tproxy
sudo curl -fsSL -o /etc/systemd/system/proxy-pilot-tproxy.service \
  https://raw.githubusercontent.com/amirhosein2004/proxy-pilot/main/deploy/proxy-pilot-tproxy.service
sudo systemctl daemon-reload
sudo systemctl enable --now proxy-pilot-tproxy
```

### Step 5: Enable in `/etc/proxy-pilot/config.yaml`
Add the `transparent` block under `routing`:

```yaml
routing:
  mode: "whitelist"
  whitelist_domains:
    - "domain:telegram.org"
    - "domain:googleapis.com"
  transparent:
    enabled: true
    tproxy_port: 12345
    dns_port: 1053
    dnsmasq_conf_path: "/etc/dnsmasq.d/proxy-pilot.conf"
    nft_table: "proxy_pilot"
    nft_set: "proxy_v4"
```

Restart `proxy-pilot` to sync Xray and `dnsmasq`:

```bash
sudo systemctl restart proxy-pilot
```

---

## Verify Everything Works

Check the `proxy-pilot` and Xray configuration, services, `nftables` table and set, `dnsmasq` drop-in, and Docker DNS settings together:

```bash
sudo proxy-pilot transparent status
```

Run these 5 checks on the server:

```bash
# 1. Check nftables & routing rules
sudo /usr/local/bin/proxy-pilot-tproxy status

# 2. Test Telegram from a container WITHOUT HTTPS_PROXY (should return HTTP 302 / 200)
docker run --rm curlimages/curl:latest -sI --max-time 8 https://api.telegram.org/ | head -n 1

# 3. Confirm Telegram's real IP was added to @proxy_v4
sudo nft list set inet proxy_pilot proxy_v4

# 4. Test a normal/domestic site (goes 100% direct)
docker run --rm curlimages/curl:latest -sI --max-time 8 https://www.tsetmc.com/ | head -n 1

# 5. Security check: ports 53, 1053, and 12345 must NOT listen on 0.0.0.0 or your public IP
ss -tulnp | grep -E '(:53|:12345|:1053)\b'
```

---

## Rollback / Uninstall

To cleanly remove all firewall rules and configs without affecting Docker or normal traffic:

```bash
sudo systemctl disable --now proxy-pilot-tproxy
sudo rm -f /etc/systemd/system/proxy-pilot-tproxy.service /usr/local/bin/proxy-pilot-tproxy
sudo rm -f /etc/dnsmasq.d/proxy-pilot.conf /etc/dnsmasq.d/00-proxy-pilot-base.conf
sudo systemctl daemon-reload
```

*(Optionally remove `"dns"` from `/etc/docker/daemon.json` and run `sudo systemctl restart docker`.)*
