use std::collections::HashMap;

use serde_json::{Value, json};

use crate::error::{PilotError, Result};

#[derive(Debug, Clone)]
pub struct ParsedVless {
    pub name: String,
    pub outbound_tag: String,
    pub outbound_json: Value,
}

/// Parse a `vless://uuid@host:port?params#name` URI into an Xray outbound JSON object.
pub fn parse_vless_uri(uri: &str) -> Result<ParsedVless> {
    let rest = uri
        .trim()
        .strip_prefix("vless://")
        .ok_or_else(|| PilotError::Config("URI must start with vless://".into()))?;

    let (without_frag, raw_name) = match rest.split_once('#') {
        Some((left, frag)) => (left, percent_decode(frag)),
        None => (rest, String::new()),
    };

    let (authority, query_str) = match without_frag.split_once('?') {
        Some((left, q)) => (left, q),
        None => (without_frag, ""),
    };

    let (uuid, host_port) = authority
        .split_once('@')
        .ok_or_else(|| PilotError::Config("vless URI missing '@' separator".into()))?;
    if uuid.trim().is_empty() {
        return Err(PilotError::Config("vless URI has empty uuid".into()));
    }

    let (raw_host, port_str) = host_port
        .rsplit_once(':')
        .ok_or_else(|| PilotError::Config("vless URI missing ':port'".into()))?;
    let host = raw_host.trim_start_matches('[').trim_end_matches(']');
    if host.is_empty() {
        return Err(PilotError::Config("vless URI has empty host".into()));
    }
    let port: u16 = port_str
        .parse()
        .map_err(|_| PilotError::Config(format!("invalid port in vless URI: {port_str}")))?;
    if port == 0 {
        return Err(PilotError::Config("vless URI port must be > 0".into()));
    }

    let params = parse_query(query_str);
    let name = if raw_name.trim().is_empty() {
        format!("{host}:{port}")
    } else {
        raw_name.trim().to_string()
    };
    let outbound_tag = sanitize_tag(&name, host, port);
    let outbound_json = build_xray_outbound(&outbound_tag, uuid, host, port, &params);

    Ok(ParsedVless {
        name,
        outbound_tag,
        outbound_json,
    })
}

fn build_xray_outbound(
    tag: &str,
    uuid: &str,
    host: &str,
    port: u16,
    params: &HashMap<String, String>,
) -> Value {
    let encryption = params
        .get("encryption")
        .map(String::as_str)
        .unwrap_or("none");
    let flow = params.get("flow").map(String::as_str).unwrap_or("");
    let network = params.get("type").map(String::as_str).unwrap_or("tcp");
    let security = params.get("security").map(String::as_str).unwrap_or("none");

    let mut stream = json!({
        "network": network,
        "security": security,
    });

    if security == "reality" {
        stream["realitySettings"] = json!({
            "serverName": params.get("sni").cloned().unwrap_or_default(),
            "fingerprint": params.get("fp").cloned().unwrap_or_else(|| "chrome".into()),
            "publicKey": params.get("pbk").cloned().unwrap_or_default(),
            "shortId": params.get("sid").cloned().unwrap_or_default(),
            "spiderX": params.get("spx").cloned().unwrap_or_else(|| "/".into()),
        });
    } else if security == "tls" {
        stream["tlsSettings"] = json!({
            "serverName": params.get("sni").cloned().unwrap_or_else(|| host.to_string()),
            "fingerprint": params.get("fp").cloned().unwrap_or_else(|| "chrome".into()),
        });
    }

    json!({
        "tag": tag,
        "protocol": "vless",
        "settings": {
            "vnext": [{
                "address": host,
                "port": port,
                "users": [{
                    "id": uuid,
                    "encryption": encryption,
                    "flow": flow,
                }]
            }]
        },
        "streamSettings": stream,
    })
}

fn parse_query(query: &str) -> HashMap<String, String> {
    query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .map(|(k, v)| (k.to_string(), percent_decode(v)))
        .collect()
}

fn sanitize_tag(name: &str, host: &str, port: u16) -> String {
    let ascii: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if ascii.is_empty() {
        format!("vless-{host}-{port}")
    } else {
        format!("vless-{ascii}")
    }
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(hex_str) = std::str::from_utf8(&bytes[i + 1..i + 3])
            && let Ok(val) = u8::from_str_radix(hex_str, 16)
        {
            out.push(val);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_vless_reality_uri() {
        let uri = "vless://00000000-0000-0000-0000-000000000001@example.com:443?encryption=none&flow=xtls-rprx-vision&security=reality&sni=example.org&fp=chrome&pbk=TEST_PBK&sid=abcd1234&type=tcp#Paris-1";
        let parsed = parse_vless_uri(uri).unwrap();
        assert_eq!(parsed.name, "Paris-1");
        assert_eq!(parsed.outbound_tag, "vless-Paris-1");
        assert_eq!(parsed.outbound_json["protocol"], "vless");
        assert_eq!(
            parsed.outbound_json["streamSettings"]["realitySettings"]["publicKey"],
            "TEST_PBK"
        );
    }

    #[test]
    fn rejects_non_vless_uri() {
        assert!(parse_vless_uri("https://example.com").is_err());
    }

    #[test]
    fn rejects_empty_uuid_host_and_zero_port() {
        assert!(parse_vless_uri("vless://@example.com:443").is_err());
        assert!(parse_vless_uri("vless://uuid@:443").is_err());
        assert!(parse_vless_uri("vless://uuid@example.com:0").is_err());
    }

    #[test]
    fn parses_ipv6_host_without_brackets() {
        let parsed =
            parse_vless_uri("vless://00000000-0000-0000-0000-000000000001@[2001:db8::1]:443#v6")
                .unwrap();
        assert_eq!(
            parsed.outbound_json["settings"]["vnext"][0]["address"],
            "2001:db8::1"
        );
    }
}
