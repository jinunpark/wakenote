use std::collections::HashMap;

pub fn supports_per_app(build: u32) -> bool {
    build >= 20348
}

pub fn application_target(build: u32, pid: Option<u32>) -> Option<u32> {
    pid.filter(|_| supports_per_app(build))
}

pub fn root_pid(mut pid: u32, processes: &HashMap<u32, (u32, String)>) -> u32 {
    // Bound the walk even if Windows has reused a parent PID.
    for _ in 0..processes.len() {
        let Some((parent, image)) = processes.get(&pid) else {
            break;
        };
        if !processes
            .get(parent)
            .is_some_and(|(_, name)| name.eq_ignore_ascii_case(image))
        {
            break;
        }
        pid = *parent;
    }
    pid
}
