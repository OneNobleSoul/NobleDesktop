//! Load of the PC for the system widgets.

use crate::power::{self, Battery};
use serde::Serialize;
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Mirror of `SystemStats` in `types.ts`.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemStats {
    /// 0..=1
    pub cpu: f64,
    pub mem_used: u64,
    pub mem_total: u64,
    /// Bytes per second.
    pub net_up: u64,
    pub net_down: u64,
    pub disks: Vec<Disk>,
    pub battery: Battery,
    pub uptime_sec: u64,
    pub addresses: Vec<Address>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Disk {
    /// `C:`
    pub mount: String,
    pub label: String,
    pub used: u64,
    pub total: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Address {
    pub adapter: String,
    pub ip: String,
    /// A guess from the adapter type and its name.
    pub vpn: bool,
}

/// Load is the difference between two points in time, so the sampler remembers the last one.
pub struct Sampler {
    last_rates: Instant,
    cpu_times: CpuTimes,
    traffic: Traffic,
    last_details: Option<Instant>,
    stats: SystemStats,
}

/// Rates from a shorter span would jump. The last values are reported again instead.
const MIN_SPAN: Duration = Duration::from_millis(250);
/// Disks and addresses change rarely and take longer to read.
const DETAILS_EVERY: Duration = Duration::from_secs(10);

impl Sampler {
    /// Starts to measure. The first sample covers the time since this call.
    pub fn new() -> Self {
        Self {
            last_rates: Instant::now(),
            cpu_times: imp::cpu_times(),
            traffic: imp::traffic(),
            last_details: None,
            stats: SystemStats::default(),
        }
    }

    pub fn sample(&mut self) -> SystemStats {
        let span = self.last_rates.elapsed();
        if span >= MIN_SPAN {
            self.last_rates = Instant::now();
            self.update_rates(span);
        }
        if self.last_details.is_none_or(|last| last.elapsed() >= DETAILS_EVERY) {
            self.last_details = Some(Instant::now());
            self.stats.disks = imp::disks();
            self.stats.addresses = imp::addresses();
        }
        (self.stats.mem_used, self.stats.mem_total) = imp::memory();
        self.stats.battery = power::battery();
        self.stats.uptime_sec = imp::uptime_sec();
        self.stats.clone()
    }

    fn update_rates(&mut self, span: Duration) {
        let cpu_times = imp::cpu_times();
        self.stats.cpu = cpu_times.load_since(self.cpu_times);
        self.cpu_times = cpu_times;

        let traffic = imp::traffic();
        let (down, up) = bytes_between(&self.traffic, &traffic);
        self.stats.net_down = per_second(down, span);
        self.stats.net_up = per_second(up, span);
        self.traffic = traffic;
    }
}

impl Default for Sampler {
    fn default() -> Self {
        Self::new()
    }
}

/// Time all processors spent since the start of Windows. Windows counts idle time as kernel time.
#[derive(Debug, Clone, Copy, Default)]
struct CpuTimes {
    idle: u64,
    kernel: u64,
    user: u64,
}

impl CpuTimes {
    fn load_since(self, before: Self) -> f64 {
        let idle = self.idle.saturating_sub(before.idle);
        let total = self.kernel.saturating_sub(before.kernel) + self.user.saturating_sub(before.user);
        if total == 0 {
            return 0.0;
        }
        (total.saturating_sub(idle) as f64 / total as f64).clamp(0.0, 1.0)
    }
}

/// Received and sent bytes per network interface.
type Traffic = HashMap<u64, (u64, u64)>;

/// Bytes between two readings. An interface that was not there before starts at zero,
/// and a counter that was reset does not count.
fn bytes_between(before: &Traffic, after: &Traffic) -> (u64, u64) {
    let (mut down, mut up) = (0, 0);
    for (id, now) in after {
        if let Some(then) = before.get(id) {
            down += now.0.saturating_sub(then.0);
            up += now.1.saturating_sub(then.1);
        }
    }
    (down, up)
}

fn per_second(bytes: u64, span: Duration) -> u64 {
    (bytes as f64 / span.as_secs_f64()) as u64
}

/// VPN clients install adapters of many kinds, only the names give them away.
#[cfg(any(windows, test))]
fn sounds_like_vpn(name: &str) -> bool {
    const HINTS: [&str; 17] = [
        "vpn",
        "wireguard",
        "wintun",
        "tap-windows",
        "tailscale",
        "zerotier",
        "nordlynx",
        "proton",
        "mullvad",
        "anyconnect",
        "fortinet",
        "globalprotect",
        "pangp",
        "juniper",
        "pulse secure",
        "hamachi",
        "tunnel",
    ];
    let name = name.to_lowercase();
    HINTS.iter().any(|hint| name.contains(hint))
}

/// Leaves out addresses nobody can use: loopback, self-assigned ones, and those of the
/// Teredo tunnel, which Windows brings up on its own.
#[cfg(any(windows, test))]
fn is_reachable(ip: &std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(ip) => !ip.is_loopback() && !ip.is_link_local(),
        std::net::IpAddr::V6(ip) => !ip.is_loopback() && !ip.is_unicast_link_local() && ip.segments()[..2] != [0x2001, 0],
    }
}

#[cfg(windows)]
mod imp {
    use super::{is_reachable, sounds_like_vpn, Address, CpuTimes, Disk, Traffic};
    use std::net::IpAddr;
    use windows::core::{HSTRING, PWSTR};
    use windows::Win32::Foundation::{ERROR_BUFFER_OVERFLOW, ERROR_SUCCESS, FILETIME};
    use windows::Win32::NetworkManagement::IpHelper::{
        FreeMibTable, GetAdaptersAddresses, GetIfTable2, GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_DNS_SERVER, GAA_FLAG_SKIP_MULTICAST,
        IF_TYPE_PPP, IF_TYPE_PROP_VIRTUAL, IF_TYPE_SOFTWARE_LOOPBACK, IF_TYPE_TUNNEL, IP_ADAPTER_ADDRESSES_LH, MIB_IF_ROW2,
    };
    use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
    use windows::Win32::Networking::WinSock::{AF_INET, AF_INET6, AF_UNSPEC, SOCKADDR_IN, SOCKADDR_IN6, SOCKET_ADDRESS};
    use windows::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW};
    use windows::Win32::System::Diagnostics::Debug::{SetThreadErrorMode, SEM_FAILCRITICALERRORS, THREAD_ERROR_MODE};
    use windows::Win32::System::SystemInformation::{GetTickCount64, GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows::Win32::System::Threading::GetSystemTimes;
    use windows::Win32::System::WindowsProgramming::DRIVE_FIXED;

    pub fn cpu_times() -> CpuTimes {
        let (mut idle, mut kernel, mut user) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
        // SAFETY: writes into the three structs. They stay zero when it fails.
        let _ = unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) };
        let ticks = |time: FILETIME| u64::from(time.dwHighDateTime) << 32 | u64::from(time.dwLowDateTime);
        CpuTimes {
            idle: ticks(idle),
            kernel: ticks(kernel),
            user: ticks(user),
        }
    }

    /// Used and total physical memory.
    pub fn memory() -> (u64, u64) {
        let mut status = MEMORYSTATUSEX {
            dwLength: size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        // SAFETY: dwLength is set. The struct stays zero when it fails.
        let _ = unsafe { GlobalMemoryStatusEx(&mut status) };
        (status.ullTotalPhys.saturating_sub(status.ullAvailPhys), status.ullTotalPhys)
    }

    pub fn uptime_sec() -> u64 {
        // SAFETY: no arguments.
        unsafe { GetTickCount64() / 1000 }
    }

    /// Counters of the interfaces that move data to the outside. One packet passes several
    /// layers (VPN, virtual switch, filter drivers), only the hardware is counted. Without
    /// any hardware, for example in a container, the virtual interfaces have to do.
    pub fn traffic() -> Traffic {
        let mut table = std::ptr::null_mut();
        // SAFETY: on success `table` points to a table that has to be freed.
        if unsafe { GetIfTable2(&mut table) } != ERROR_SUCCESS {
            return Traffic::new();
        }
        // SAFETY: NumEntries rows follow the header. They are copied before the table is freed.
        let rows = unsafe {
            let rows = std::slice::from_raw_parts((*table).Table.as_ptr(), (*table).NumEntries as usize).to_vec();
            FreeMibTable(table.cast());
            rows
        };
        let layers: Vec<_> = rows
            .iter()
            .filter(|row| row.Type != IF_TYPE_SOFTWARE_LOOPBACK && !is_filter(row))
            .collect();
        let has_hardware = layers.iter().any(|row| is_hardware(row));
        let counted = layers.into_iter().filter(|row| is_hardware(row) || !has_hardware);
        // SAFETY: every variant of the union is a plain 64 bit number.
        counted
            .map(|row| (unsafe { row.InterfaceLuid.Value }, (row.InOctets, row.OutOctets)))
            .collect()
    }

    fn is_hardware(row: &MIB_IF_ROW2) -> bool {
        row.InterfaceAndOperStatusFlags._bitfield & 1 != 0
    }

    fn is_filter(row: &MIB_IF_ROW2) -> bool {
        row.InterfaceAndOperStatusFlags._bitfield & 2 != 0
    }

    pub fn disks() -> Vec<Disk> {
        let _quiet = QuietErrors::new();
        // SAFETY: no arguments.
        let drives = unsafe { GetLogicalDrives() };
        (0..26)
            .filter(|bit| drives >> bit & 1 == 1)
            .filter_map(|bit| disk(char::from(b'A' + bit)))
            .collect()
    }

    /// Internal drives only. Network drives can block for a long time.
    fn disk(letter: char) -> Option<Disk> {
        let root = HSTRING::from(format!("{letter}:\\"));
        let mut label = [0; 261];
        let (mut total, mut free) = (0, 0);
        // SAFETY: `root` outlives the calls, the label is passed with its length.
        unsafe {
            if GetDriveTypeW(&root) != DRIVE_FIXED {
                return None;
            }
            // Locked and damaged drives fail here and are left out.
            GetDiskFreeSpaceExW(&root, None, Some(&mut total), Some(&mut free)).ok()?;
            let _ = GetVolumeInformationW(&root, Some(&mut label), None, None, None, None);
        }
        let label = String::from_utf16_lossy(&label).trim_end_matches('\0').to_owned();
        Some(Disk {
            mount: format!("{letter}:"),
            label,
            used: total.saturating_sub(free),
            total,
        })
    }

    /// Stops Windows from showing "insert a disk" messages while drives are read.
    struct QuietErrors(THREAD_ERROR_MODE);

    impl QuietErrors {
        fn new() -> Self {
            let mut before = THREAD_ERROR_MODE::default();
            // SAFETY: changes only the current thread.
            let _ = unsafe { SetThreadErrorMode(SEM_FAILCRITICALERRORS, Some(&mut before)) };
            Self(before)
        }
    }

    impl Drop for QuietErrors {
        fn drop(&mut self) {
            // SAFETY: as in `new`.
            let _ = unsafe { SetThreadErrorMode(self.0, None) };
        }
    }

    /// Addresses of all connected adapters. IPv6 only where there is no IPv4.
    pub fn addresses() -> Vec<Address> {
        let Some(buffer) = adapter_list() else { return Vec::new() };
        let mut addresses = Vec::new();
        let mut next: *const IP_ADAPTER_ADDRESSES_LH = buffer.as_ptr().cast();
        // SAFETY: Windows built a linked list inside of the buffer, which outlives the loop.
        while let Some(adapter) = unsafe { next.as_ref() } {
            next = adapter.Next;
            if adapter.OperStatus != IfOperStatusUp || adapter.IfType == IF_TYPE_SOFTWARE_LOOPBACK {
                continue;
            }
            let Some(ip) = best_address(adapter) else { continue };
            // SAFETY: both names are NUL terminated strings inside of the buffer.
            let (name, description) = unsafe { (text(adapter.FriendlyName), text(adapter.Description)) };
            let virtual_type = [IF_TYPE_PPP, IF_TYPE_PROP_VIRTUAL, IF_TYPE_TUNNEL].contains(&adapter.IfType);
            let vpn = virtual_type || sounds_like_vpn(&name) || sounds_like_vpn(&description);
            addresses.push(Address {
                adapter: name,
                ip: ip.to_string(),
                vpn,
            });
        }
        addresses
    }

    /// Raw result of GetAdaptersAddresses, aligned for its structs.
    fn adapter_list() -> Option<Vec<u64>> {
        let flags = GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER;
        let mut size = 16 * 1024;
        // The list can grow between two calls, so the new size may be too small again.
        for _ in 0..4 {
            let mut buffer = vec![0_u64; (size as usize).div_ceil(8)];
            // SAFETY: the buffer has at least `size` bytes.
            let result = unsafe { GetAdaptersAddresses(AF_UNSPEC.0.into(), flags, None, Some(buffer.as_mut_ptr().cast()), &mut size) };
            if result == ERROR_SUCCESS.0 {
                return Some(buffer);
            }
            if result != ERROR_BUFFER_OVERFLOW.0 {
                return None;
            }
        }
        None
    }

    fn best_address(adapter: &IP_ADAPTER_ADDRESSES_LH) -> Option<IpAddr> {
        let mut found = None;
        let mut next = adapter.FirstUnicastAddress;
        // SAFETY: linked list inside of the buffer the adapter lives in.
        while let Some(entry) = unsafe { next.as_ref() } {
            next = entry.Next;
            // SAFETY: as above.
            let Some(ip) = unsafe { ip_address(&entry.Address) }.filter(is_reachable) else {
                continue;
            };
            if ip.is_ipv4() {
                return Some(ip);
            }
            found = found.or(Some(ip));
        }
        found
    }

    /// # Safety
    /// The address must point to a socket address of the stated length.
    unsafe fn ip_address(address: &SOCKET_ADDRESS) -> Option<IpAddr> {
        let length = address.iSockaddrLength as usize;
        // SAFETY: the family says which struct it is, and the length is checked before it is read.
        unsafe {
            match address.lpSockaddr.as_ref()?.sa_family {
                AF_INET if length >= size_of::<SOCKADDR_IN>() => {
                    let address = &*address.lpSockaddr.cast::<SOCKADDR_IN>();
                    Some(IpAddr::from(u32::from_be(address.sin_addr.S_un.S_addr).to_be_bytes()))
                }
                AF_INET6 if length >= size_of::<SOCKADDR_IN6>() => {
                    let address = &*address.lpSockaddr.cast::<SOCKADDR_IN6>();
                    Some(IpAddr::from(address.sin6_addr.u.Byte))
                }
                _ => None,
            }
        }
    }

    /// # Safety
    /// `text` must be null or a NUL terminated string.
    unsafe fn text(text: PWSTR) -> String {
        if text.is_null() {
            return String::new();
        }
        // SAFETY: guaranteed by the caller.
        String::from_utf16_lossy(unsafe { text.as_wide() })
    }
}

#[cfg(not(windows))]
mod imp {
    use super::{Address, CpuTimes, Disk, Traffic};

    pub fn cpu_times() -> CpuTimes {
        CpuTimes::default()
    }

    pub fn memory() -> (u64, u64) {
        (0, 0)
    }

    pub fn uptime_sec() -> u64 {
        0
    }

    pub fn traffic() -> Traffic {
        Traffic::new()
    }

    pub fn disks() -> Vec<Disk> {
        Vec::new()
    }

    pub fn addresses() -> Vec<Address> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_load_ignores_idle_time() {
        let before = CpuTimes {
            idle: 100,
            kernel: 200,
            user: 50,
        };
        let after = CpuTimes {
            idle: 175,
            kernel: 280,
            user: 70,
        };
        assert_eq!(after.load_since(before), 0.25);
        assert_eq!(before.load_since(before), 0.0);
        assert_eq!(CpuTimes::default().load_since(before), 0.0);
    }

    #[test]
    fn traffic_survives_changes_of_the_interfaces() {
        let before = Traffic::from([(1, (1_000, 100)), (2, (5_000, 500)), (3, (1, 1))]);
        let after = Traffic::from([(1, (1_500, 110)), (2, (10, 5)), (4, (9_000_000, 9_000_000))]);
        assert_eq!(bytes_between(&before, &after), (500, 10));
        assert_eq!(per_second(500, Duration::from_millis(500)), 1_000);
    }

    #[test]
    fn vpn_names() {
        for name in ["WireGuard Tunnel", "OpenVPN TAP-Windows6", "Tailscale", "NordLynx"] {
            assert!(sounds_like_vpn(name), "{name}");
        }
        for name in ["Ethernet", "WLAN", "Intel(R) Wi-Fi 6 AX200", "Hyper-V Virtual Ethernet Adapter"] {
            assert!(!sounds_like_vpn(name), "{name}");
        }
    }

    #[test]
    fn useless_addresses_are_left_out() {
        for ip in ["127.0.0.1", "169.254.3.4", "::1", "fe80::1", "2001:0:abcd::1"] {
            assert!(!is_reachable(&ip.parse().unwrap()), "{ip}");
        }
        for ip in ["192.0.2.24", "10.0.0.1", "2001:db8::1", "fd00::1"] {
            assert!(is_reachable(&ip.parse().unwrap()), "{ip}");
        }
    }

    #[test]
    fn json_matches_the_ui() {
        let stats = SystemStats {
            disks: vec![Disk::default()],
            addresses: vec![Address::default()],
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(stats).unwrap(),
            serde_json::json!({
                "cpu": 0.0, "memUsed": 0, "memTotal": 0, "netUp": 0, "netDown": 0,
                "disks": [{ "mount": "", "label": "", "used": 0, "total": 0 }],
                "battery": { "present": false, "percent": 0, "charging": false },
                "uptimeSec": 0,
                "addresses": [{ "adapter": "", "ip": "", "vpn": false }],
            })
        );
    }

    #[cfg(windows)]
    #[test]
    fn a_sample_has_plausible_values() {
        let mut sampler = Sampler::new();
        let start = Instant::now();
        while start.elapsed() < MIN_SPAN + Duration::from_millis(50) {
            std::hint::black_box(0);
        }
        let stats = sampler.sample();
        assert!(stats.cpu > 0.0 && stats.cpu <= 1.0, "{}", stats.cpu);
        assert!(stats.mem_used > 0 && stats.mem_used < stats.mem_total);
        let system = stats.disks.iter().find(|disk| disk.mount == "C:").unwrap();
        assert!(system.used > 0 && system.used <= system.total);
        assert!(stats.uptime_sec > 0);
        for address in &stats.addresses {
            assert!(address.ip.parse::<std::net::IpAddr>().is_ok_and(|ip| !ip.is_loopback()));
        }

        // Too soon for new rates, so the old ones stay. Reading the disks may have taken longer than that.
        sampler.last_rates = Instant::now();
        assert_eq!(sampler.sample().cpu, stats.cpu);
    }
}
