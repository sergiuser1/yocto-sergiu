use std::fs;
use std::thread;
use std::time::Duration;

const INTERVAL: Duration = Duration::from_secs(10);

fn read_trimmed(path: &str) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

fn uptime_secs() -> Option<u64> {
    let raw = read_trimmed("/proc/uptime")?;
    let secs: f64 = raw.split_whitespace().next()?.parse().ok()?;
    Some(secs as u64)
}

fn load_1m() -> Option<f64> {
    let raw = read_trimmed("/proc/loadavg")?;
    raw.split_whitespace().next()?.parse().ok()
}

fn mem_available_kb() -> Option<u64> {
    let raw = fs::read_to_string("/proc/meminfo").ok()?;
    raw.lines()
        .find(|l| l.starts_with("MemAvailable:"))?
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()
}

fn cpu_temp_mc() -> Option<i64> {
    read_trimmed("/sys/class/thermal/thermal_zone0/temp")?
        .parse()
        .ok()
}

fn json_or_null<T: ToString>(v: Option<T>) -> String {
    v.map(|v| v.to_string()).unwrap_or_else(|| "null".into())
}

fn main() {
    // Read once; not JSON-escaped, which is fine for normal hostnames.
    let hostname = read_trimmed("/proc/sys/kernel/hostname").unwrap_or_else(|| "unknown".into());

    loop {
        println!(
            "{{\"host\":\"{}\",\"uptime_s\":{},\"load_1m\":{},\"mem_available_kb\":{},\"cpu_temp_mc\":{}}}",
            hostname,
            json_or_null(uptime_secs()),
            json_or_null(load_1m()),
            json_or_null(mem_available_kb()),
            json_or_null(cpu_temp_mc()),
        );
        thread::sleep(INTERVAL);
    }
}
