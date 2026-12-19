use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// Só endereços de internet pública: nada de loopback, rede privada, link-local (inclui o serviço de
/// metadados da nuvem, 169.254.169.254), compartilhado de operadora, documentação ou reservado.
pub fn ip_publico(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => ipv4_publico(v4),
        IpAddr::V6(v6) => ipv6_publico(v6),
    }
}

fn ipv4_publico(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    let compartilhado_de_operadora = a == 100 && (64..=127).contains(&b);
    let teste_de_rede = a == 198 && (b == 18 || b == 19);
    let protocolos_da_iana = a == 192 && b == 0 && c == 0;
    let reservado = a >= 240;

    !(ip.is_unspecified()
        || ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.is_multicast()
        || a == 0
        || compartilhado_de_operadora
        || teste_de_rede
        || protocolos_da_iana
        || reservado)
}

fn ipv6_publico(ip: Ipv6Addr) -> bool {
    if let Some(v4) = ip.to_ipv4_mapped() {
        return ipv4_publico(v4);
    }
    let primeiro = ip.segments()[0];
    let local_unico = primeiro & 0xfe00 == 0xfc00;
    let link_local = primeiro & 0xffc0 == 0xfe80;
    let documentacao = primeiro == 0x2001 && ip.segments()[1] == 0x0db8;
    let traducao_nat64 = primeiro == 0x0064 && ip.segments()[1] == 0xff9b;

    !(ip.is_unspecified()
        || ip.is_loopback()
        || ip.is_multicast()
        || local_unico
        || link_local
        || documentacao
        || traducao_nat64)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn publico(texto: &str) -> bool {
        ip_publico(texto.parse().unwrap())
    }

    #[test]
    fn aceita_enderecos_publicos() {
        for ip in [
            "8.8.8.8",
            "1.1.1.1",
            "104.18.7.192",
            "2606:4700:4700::1111",
            "2a00:1450:4001:81b::200e",
        ] {
            assert!(publico(ip), "{ip}");
        }
    }

    #[test]
    fn ca_rf02_4_recusa_loopback_rede_privada_e_metadados_da_nuvem() {
        for ip in [
            "127.0.0.1",
            "127.8.8.8",
            "0.0.0.0",
            "10.0.0.5",
            "172.16.0.1",
            "172.31.255.255",
            "192.168.1.10",
            "169.254.169.254",
            "100.64.0.1",
            "100.127.255.255",
            "198.18.0.1",
            "192.0.0.1",
            "192.0.2.1",
            "224.0.0.1",
            "240.0.0.1",
            "255.255.255.255",
        ] {
            assert!(!publico(ip), "{ip}");
        }
    }

    #[test]
    fn recusa_enderecos_ipv6_internos_e_ipv4_embutido() {
        for ip in [
            "::1",
            "::",
            "fe80::1",
            "fc00::1",
            "fd12:3456::1",
            "ff02::1",
            "2001:db8::1",
            "64:ff9b::808:808",
        ] {
            assert!(!publico(ip), "{ip}");
        }
        assert!(!publico("::ffff:127.0.0.1"));
        assert!(!publico("::ffff:10.0.0.1"));
        assert!(publico("::ffff:8.8.8.8"));
    }

    #[test]
    fn limites_das_faixas_privadas_de_172_e_100() {
        assert!(publico("172.15.255.255"));
        assert!(publico("172.32.0.1"));
        assert!(publico("100.63.255.255"));
        assert!(publico("100.128.0.1"));
    }
}
