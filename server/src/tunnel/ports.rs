use anyhow::{anyhow, Result};
use bit_vec::BitVec;
use std::collections::HashMap;
use std::net::{TcpListener as StdTcpListener, UdpSocket as StdUdpSocket};
use std::sync::Mutex;

const MAX_PORT: u16 = 65535;
const MIN_AUTO_PORT: u16 = 1024;
const MAX_TRY_TIMES: usize = 64;

#[derive(Debug, Clone, Copy)]
pub enum NetType {
    Tcp,
    Udp,
}
struct PortTableInner {
    occupied: BitVec,
    name_map: HashMap<u16, String>,
    cursor: u16,
}
pub struct PortTable {
    allowed: BitVec,
    inner: Mutex<PortTableInner>,
    bind_addr: String,
    net_type: NetType,
}
impl PortTable {
    pub fn new(ranges: &[(u16, u16)], bind_addr: String, net_type: NetType) -> Self {
        let mut allowed = BitVec::from_elem(MAX_PORT as usize + 1, false);
        if ranges.is_empty() {
            for i in 1..=MAX_PORT as usize {
                allowed.set(i, true);
            }
        } else {
            for &(start, end) in ranges {
                for port in start as usize..=end as usize {
                    allowed.set(port, true);
                }
            }
        }

        let inner = PortTableInner {
            occupied: BitVec::from_elem(MAX_PORT as usize + 1, false),
            name_map: HashMap::new(),
            cursor: MIN_AUTO_PORT,
        };

        Self {
            allowed,
            inner: Mutex::new(inner),
            bind_addr,
            net_type,
        }
    }
    fn is_port_available(&self, port: u16) -> bool {
        let addr = format!("{}:{}", self.bind_addr, port);
        match self.net_type {
            NetType::Tcp => StdTcpListener::bind(&addr).is_ok(),
            NetType::Udp => StdUdpSocket::bind(&addr).is_ok(),
        }
    }
    pub fn claim(&self, port: u16, tunnel_name: &str) -> Result<()> {
        if port == 0 {
            return Err(anyhow!("claim called with port 0"));
        }
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());

        if !self.allowed[port as usize] {
            return Err(anyhow!("port {port} is not in allowPorts range"));
        }

        if inner.occupied[port as usize] {
            let existing = inner
                .name_map
                .get(&port)
                .map(|s| s.as_str())
                .unwrap_or("unknown");
            return Err(anyhow!(
                "port {port} is already in use by tunnel `{existing}`"
            ));
        }

        if !self.is_port_available(port) {
            return Err(anyhow!("port {port} is unavailable"));
        }

        inner.occupied.set(port as usize, true);
        inner.name_map.insert(port, tunnel_name.to_string());
        Ok(())
    }

    pub fn allocate(&self, tunnel_name: &str) -> Result<u16> {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let mut probe_failures = 0u16;
        let mut candidate = inner.cursor;

        loop {
            if candidate > MAX_PORT {
                candidate = MIN_AUTO_PORT;
            }

            let port_idx = candidate as usize;
            let is_allowed = self.allowed[port_idx];
            let is_free = !inner.occupied[port_idx];

            if is_allowed && is_free {
                if self.is_port_available(candidate) {
                    inner.occupied.set(port_idx, true);
                    inner.name_map.insert(candidate, tunnel_name.to_string());
                    inner.cursor = candidate + 1;
                    if inner.cursor < MIN_AUTO_PORT {
                        inner.cursor = MIN_AUTO_PORT;
                    }
                    return Ok(candidate);
                }
                probe_failures += 1;
            }

            candidate += 1;

            if probe_failures >= MAX_TRY_TIMES as u16 {
                return Err(anyhow!(
                    "no available port after {MAX_TRY_TIMES} probe failures in allowPorts range"
                ));
            }
        }
    }

    pub fn release(&self, port: u16, tunnel_name: &str) {
        if port == 0 {
            return;
        }
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if inner
            .name_map
            .get(&port)
            .map(|n| n == tunnel_name)
            .unwrap_or(false)
        {
            inner.occupied.set(port as usize, false);
            inner.name_map.remove(&port);
        }
    }

    #[allow(dead_code)]
    pub fn owner_of(&self, port: u16) -> Option<String> {
        let inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.name_map.get(&port).cloned()
    }
}
