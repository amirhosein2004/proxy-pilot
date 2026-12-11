#!/usr/bin/env bash
set -euo pipefail

# Idempotent nftables + TPROXY policy routing manager for Docker split-tunneling.
# Only traffic from Docker interfaces destined to IPs in @proxy_v4 (populated by dnsmasq
# from routing.whitelist_domains) is redirected to Xray's loopback TPROXY port.
# Normal traffic, container-to-container traffic, LAN, SSH, and inbound ports are untouched.

NFT_TABLE="${PROXY_PILOT_NFT_TABLE:-proxy_pilot}"
NFT_SET="${PROXY_PILOT_NFT_SET:-proxy_v4}"
TPROXY_PORT="${PROXY_PILOT_TPROXY_PORT:-12345}"
FWMARK="${PROXY_PILOT_FWMARK:-0x1}"
ROUTE_TABLE="${PROXY_PILOT_ROUTE_TABLE:-100}"
SET_TIMEOUT="${PROXY_PILOT_SET_TIMEOUT:-1h}"

require_root() {
  if [[ "$(id -u)" -ne 0 ]]; then
    echo "Error: run this script as root (sudo)." >&2
    exit 1
  fi
}

apply_rules() {
  require_root

  # 1. Policy routing for marked TPROXY packets (idempotent)
  if ! ip -4 rule list | grep -q "fwmark ${FWMARK} lookup ${ROUTE_TABLE}"; then
    ip -4 rule add fwmark "${FWMARK}" lookup "${ROUTE_TABLE}"
  fi
  ip -4 route replace local 0.0.0.0/0 dev lo table "${ROUTE_TABLE}"

  # Ensure host firewalls (e.g. UFW) do not drop TPROXY-marked packets entering INPUT
  if command -v iptables >/dev/null 2>&1 && ! iptables -C INPUT -m mark --mark "${FWMARK}" -j ACCEPT 2>/dev/null; then
    iptables -I INPUT 1 -m mark --mark "${FWMARK}" -j ACCEPT
  fi

  # 2. Dedicated nftables table (does not touch Docker's ip nat / ip filter tables)
  if nft list table inet "${NFT_TABLE}" >/dev/null 2>&1; then
    nft delete table inet "${NFT_TABLE}"
  fi

  nft -f - <<EOF
table inet ${NFT_TABLE} {
  set ${NFT_SET} {
    type ipv4_addr
    flags timeout
    timeout ${SET_TIMEOUT}
  }

  chain prerouting {
    type filter hook prerouting priority mangle; policy accept;

    # Never intercept local, RFC1918, container-to-container, link-local, or multicast traffic
    ip daddr { 127.0.0.0/8, 10.0.0.0/8, 172.16.0.0/12, 192.168.0.0/16, 169.254.0.0/16, 224.0.0.0/4, 255.255.255.255/32 } return

    # Only intercept traffic originating from Docker bridges whose destination is in @${NFT_SET}
    iifname "docker0" ip daddr @${NFT_SET} meta l4proto { tcp, udp } tproxy ip to 127.0.0.1:${TPROXY_PORT} meta mark set ${FWMARK} accept
    iifname "br-*" ip daddr @${NFT_SET} meta l4proto { tcp, udp } tproxy ip to 127.0.0.1:${TPROXY_PORT} meta mark set ${FWMARK} accept
  }
}
EOF

  echo "Applied transparent split-tunnel rules (table inet ${NFT_TABLE}, set @${NFT_SET}, TPROXY 127.0.0.1:${TPROXY_PORT})."
}

clean_rules() {
  require_root

  if nft list table inet "${NFT_TABLE}" >/dev/null 2>&1; then
    nft delete table inet "${NFT_TABLE}"
  fi

  if command -v iptables >/dev/null 2>&1; then
    while iptables -C INPUT -m mark --mark "${FWMARK}" -j ACCEPT 2>/dev/null; do
      iptables -D INPUT -m mark --mark "${FWMARK}" -j ACCEPT || break
    done
  fi

  while ip -4 rule list | grep -q "fwmark ${FWMARK} lookup ${ROUTE_TABLE}"; do
    ip -4 rule del fwmark "${FWMARK}" lookup "${ROUTE_TABLE}" || break
  done
  ip -4 route flush table "${ROUTE_TABLE}" 2>/dev/null || true

  echo "Cleaned transparent split-tunnel rules (table inet ${NFT_TABLE} and route table ${ROUTE_TABLE})."
}

show_status() {
  echo "=== nftables (inet ${NFT_TABLE}) ==="
  nft list table inet "${NFT_TABLE}" 2>/dev/null || echo "(not loaded)"
  echo "=== ip rule (fwmark ${FWMARK}) ==="
  ip -4 rule list | grep "lookup ${ROUTE_TABLE}" || echo "(none)"
  echo "=== ip route (table ${ROUTE_TABLE}) ==="
  ip -4 route show table "${ROUTE_TABLE}" 2>/dev/null || echo "(empty)"
}

case "${1:-}" in
  apply)  apply_rules ;;
  clean)  clean_rules ;;
  status) show_status ;;
  *)
    echo "Usage: $0 {apply|clean|status}" >&2
    exit 2
    ;;
esac
