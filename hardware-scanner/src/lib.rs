use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use sysinfo::{System, SystemExt, CpuExt, DiskExt, NetworkExt};
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct HardwareInfo {
    pub os: OsInfo,
    pub cpu: CpuInfo,
    pub memory: MemoryInfo,
    pub disks: Vec<DiskInfo>,
    pub network: Vec<NetworkInfo>,
}

#[derive(Serialize, Deserialize)]
pub struct OsInfo {
    pub name: String,
    pub version: String,
    pub kernel_version: String,
    pub arch: String,
}

#[derive(Serialize, Deserialize)]
pub struct CpuInfo {
    pub cores: usize,
    pub vendor: String,
    pub brand: String,
    pub frequency: u64,
}

#[derive(Serialize, Deserialize)]
pub struct MemoryInfo {
    pub total: u64,
    pub free: u64,
    pub used: u64,
}

#[derive(Serialize, Deserialize)]
pub struct DiskInfo {
    pub name: String,
    pub mount_point: String,
    pub file_system: String,
    pub total_space: u64,
    pub available_space: u64,
    pub is_removable: bool,
}

#[derive(Serialize, Deserialize)]
pub struct NetworkInfo {
    pub name: String,
    pub mac_address: String,
    pub received_bytes: u64,
    pub transmitted_bytes: u64,
}

/// Основная функция сканирования (доступна из других языков через FFI)
#[no_mangle]
pub extern "C" fn scan_hardware() -> *mut c_char {
    let mut sys = System::new_all();
    sys.refresh_all();

    // OS Info
    let os_info = OsInfo {
        name: System::name().unwrap_or_else(|| "Unknown".to_string()),
        version: System::os_version().unwrap_or_else(|| "Unknown".to_string()),
        kernel_version: System::kernel_version().unwrap_or_else(|| "Unknown".to_string()),
        arch: System::arch().unwrap_or_else(|| "Unknown".to_string()),
    };

    // CPU Info
    let cpus = sys.cpus();
    let cpu_info = if !cpus.is_empty() {
        let first_cpu = &cpus[0];
        CpuInfo {
            cores: cpus.len(),
            vendor: first_cpu.vendor_id().to_string(),
            brand: first_cpu.brand().to_string(),
            frequency: first_cpu.frequency(),
        }
    } else {
        CpuInfo {
            cores: 0,
            vendor: "Unknown".to_string(),
            brand: "Unknown".to_string(),
            frequency: 0,
        }
    };

    // Memory Info
    let memory_info = MemoryInfo {
        total: sys.total_memory(),
        free: sys.free_memory(),
        used: sys.used_memory(),
    };

    // Disk Info
    let disks: Vec<DiskInfo> = sys.disks().iter().map(|disk| {
        DiskInfo {
            name: disk.name().to_string_lossy().into_owned(),
            mount_point: disk.mount_point().to_string_lossy().into_owned(),
            file_system: disk.file_system().to_string_lossy().into_owned(),
            total_space: disk.total_space(),
            available_space: disk.available_space(),
            is_removable: disk.is_removable(),
        }
    }).collect();

    // Network Info
    let networks: Vec<NetworkInfo> = sys.networks().iter().map(|(name, data)| {
        NetworkInfo {
            name: name.clone(),
            mac_address: data.mac_address().to_string(),
            received_bytes: data.total_received(),
            transmitted_bytes: data.total_transmitted(),
        }
    }).collect();

    let hardware_info = HardwareInfo {
        os: os_info,
        cpu: cpu_info,
        memory: memory_info,
        disks,
        network: networks,
    };

    let json = serde_json::to_string(&hardware_info).unwrap_or_else(|_| "{}".to_string());
    CString::new(json).unwrap().into_raw()
}

/// Освобождение памяти после использования строки
#[no_mangle]
pub extern "C" fn free_string(s: *mut c_char) {
    unsafe {
        if s.is_null() { return; }
        let _ = CString::from_raw(s);
    }
}

// Пример использования внутри Rust
fn main() {
    let result = scan_hardware();
    unsafe {
        let c_str = CStr::from_ptr(result);
        println!("{}", c_str.to_string_lossy());
        free_string(result);
    }
}
