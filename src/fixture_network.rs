// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2027 Agent-IX

//! Runtime fence shared by the evaluator and its fake-provider clients.

use std::net::{Ipv4Addr, SocketAddrV4};

use ix_trace_rs::implements;

/// Parse an IPv4 loopback service address with an explicit port.
pub fn address(value: &str) -> Result<SocketAddrV4, String> {
    value
        .parse::<SocketAddrV4>()
        .ok()
        .filter(|address| *address.ip() == Ipv4Addr::LOCALHOST && address.port() != 0)
        .ok_or_else(|| "fake providers require 127.0.0.1 and a nonzero port".into())
}

/// Require an unprivileged process in a Linux network namespace with only loopback.
#[implements("FR-057-AC-38")]
#[cfg(target_os = "linux")]
pub fn verify() -> Result<(), String> {
    if rustix::process::getuid().is_root() || rustix::process::geteuid().is_root() {
        return Err("fake provider execution requires a non-root user".into());
    }
    let status = std::fs::read_to_string("/proc/thread-self/status")
        .map_err(|error| format!("read fixture process restrictions: {error}"))?;
    let devices = std::fs::read_to_string("/proc/thread-self/net/dev")
        .map_err(|error| format!("read fixture network interfaces: {error}"))?;
    let mounts = std::fs::read_to_string("/proc/thread-self/mountinfo")
        .map_err(|error| format!("read fixture mount namespace: {error}"))?;
    verify_mounts(&mounts)?;
    verify_restrictions(&status, &devices, inert_tunnel())
}

/// Fake-provider execution is available only in a Linux network namespace.
#[cfg(not(target_os = "linux"))]
pub fn verify() -> Result<(), String> {
    Err("fake provider execution requires isolated Linux loopback".into())
}

/// Verify that the outer evaluator is the kernel's PID 1 before reading an input.
#[implements("FR-057-AC-38")]
pub fn verify_supervisor() -> Result<(), String> {
    #[cfg(target_os = "linux")]
    if rustix::process::getpid().as_raw_pid() != 1 {
        return Err("fake qualification needs its evaluator as private PID 1".into());
    }
    verify_start()
}

/// Verify isolation and inherited stdio before a trusted fixture process starts.
#[cfg(target_os = "linux")]
pub fn verify_start() -> Result<(), String> {
    use std::{
        fs,
        os::unix::fs::{FileTypeExt, MetadataExt},
    };

    verify()?;
    let prover = fs::metadata("/proc/thread-self/exe").map_err(|error| error.to_string())?;
    let init = fs::metadata("/proc/1/exe")
        .map_err(|_| "fake qualification needs its evaluator as private PID 1")?;
    let own_namespace =
        fs::read_link("/proc/thread-self/ns/pid").map_err(|error| error.to_string())?;
    let init_namespace = fs::read_link("/proc/1/ns/pid").map_err(|error| error.to_string())?;
    if !trusted_pid_root(
        (prover.dev(), prover.ino()),
        (init.dev(), init.ino()),
        own_namespace == init_namespace,
    ) {
        return Err("fake qualification needs its evaluator as private PID 1".into());
    }

    let descriptors = fs::read_dir("/proc/thread-self/fd")
        .map_err(|error| format!("read fixture inherited descriptors: {error}"))?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|error| format!("enumerate fixture descriptors: {error}"))?;
    let null = fs::metadata("/dev/null").map_err(|error| error.to_string())?;
    let is_init = rustix::process::getpid().as_raw_pid() == 1;
    let mut stdio = [false; 3];
    for path in descriptors {
        let target = match fs::read_link(&path) {
            Ok(target) => target,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("read fixture descriptor: {error}")),
        };
        let number = path
            .file_name()
            .and_then(|name| name.to_str())
            .and_then(|name| name.parse::<u8>().ok())
            .filter(|number| *number <= 2)
            .ok_or("fake qualification inherited a non-stdio descriptor")?;
        let metadata = fs::metadata(&path).map_err(|error| error.to_string())?;
        let null_device = target == std::path::Path::new("/dev/null")
            && metadata.file_type().is_char_device()
            && metadata.rdev() == null.rdev();
        let anonymous_pipe = target
            .to_str()
            .is_some_and(|target| target.starts_with("pipe:["))
            && metadata.file_type().is_fifo();
        let info = fs::read_to_string(format!("/proc/thread-self/fdinfo/{number}"))
            .map_err(|error| format!("read fixture descriptor mode: {error}"))?;
        let access = info
            .lines()
            .find_map(|line| line.strip_prefix("flags:"))
            .and_then(|flags| u32::from_str_radix(flags.trim(), 8).ok())
            .map(|flags| flags & 3);
        if !allowed_stdio(is_init, number, null_device, anonymous_pipe, access) {
            return Err(format!(
                "fake qualification inherited an unapproved stdio descriptor {number}"
            ));
        }
        stdio[usize::from(number)] = true;
    }
    if stdio.into_iter().any(|present| !present) {
        return Err("fake qualification requires all three standard descriptors".into());
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn trusted_pid_root(current: (u64, u64), init: (u64, u64), same_namespace: bool) -> bool {
    same_namespace && current == init
}

#[cfg(target_os = "linux")]
fn allowed_stdio(
    is_init: bool,
    number: u8,
    null_device: bool,
    anonymous_pipe: bool,
    access: Option<u32>,
) -> bool {
    match (number, access) {
        (0, Some(0 | 2)) if null_device => true,
        (0, Some(0)) => !is_init && anonymous_pipe,
        (1 | 2, Some(1 | 2)) if null_device => true,
        (1 | 2, Some(1)) => anonymous_pipe,
        _ => false,
    }
}

/// Fake-provider execution is available only in a Linux network namespace.
#[cfg(not(target_os = "linux"))]
pub fn verify_start() -> Result<(), String> {
    verify()
}

#[cfg(target_os = "linux")]
fn inert_tunnel() -> bool {
    let Ok(flags) = std::fs::read_to_string("/sys/class/net/tunl0/flags") else {
        return false;
    };
    let down = flags
        .trim()
        .strip_prefix("0x")
        .and_then(|flags| u32::from_str_radix(flags, 16).ok())
        .is_some_and(|flags| flags & 0x41 == 0);
    down && std::fs::read_to_string("/proc/thread-self/net/route").is_ok_and(|routes| {
        !routes
            .lines()
            .any(|line| line.split_whitespace().next() == Some("tunl0"))
    }) && std::fs::read_to_string("/proc/thread-self/net/ipv6_route").is_ok_and(|routes| {
        !routes
            .lines()
            .any(|line| line.split_whitespace().last() == Some("tunl0"))
    })
}

#[cfg(target_os = "linux")]
fn verify_restrictions(status: &str, devices: &str, inert_tunnel: bool) -> Result<(), String> {
    let field = |name: &str| {
        status
            .lines()
            .filter_map(|line| line.split_once(':'))
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value.trim())
    };
    if field("NoNewPrivs") != Some("1")
        || ["CapEff", "CapPrm", "CapAmb"].into_iter().any(|name| {
            field(name).and_then(|value| u64::from_str_radix(value, 16).ok()) != Some(0)
        })
    {
        return Err(
            "fake provider runtime requires no-new-privileges and no process capabilities".into(),
        );
    }
    let mut interfaces = devices
        .lines()
        .filter_map(|line| line.split_once(':'))
        .map(|(device, _)| device.trim())
        .filter(|device| !inert_tunnel || *device != "tunl0");
    if interfaces.next() != Some("lo") || interfaces.next().is_some() {
        return Err("fake provider runtime must have only a loopback network interface".into());
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn verify_mounts(mounts: &str) -> Result<(), String> {
    let mut root = false;
    let mut dev = None;
    for line in mounts.lines() {
        let (mount, filesystem) = line
            .split_once(" - ")
            .and_then(|(mount, filesystem)| Some((mount, filesystem.split_whitespace().next()?)))
            .ok_or("fake provider runtime could not read the mount namespace")?;
        let mut fields = mount.split_whitespace().skip(2);
        let device = fields.next().ok_or("fixture mount device is missing")?;
        let base = fields.next().ok_or("fixture mount root is missing")?;
        let target = fields.next().ok_or("fixture mount target is missing")?;
        let options = fields.next().ok_or("fixture mount access is missing")?;
        let read_only = options.split(',').any(|option| option == "ro");
        let allowed = match (target, filesystem) {
            ("/", "overlay") if base == "/" && !root => {
                root = true;
                true
            }
            ("/dev", "tmpfs") if base == "/" && dev.is_none() => {
                dev = Some(device);
                true
            }
            ("/proc", "proc")
            | ("/dev/pts", "devpts")
            | ("/dev/shm", "tmpfs")
            | ("/dev/mqueue", "mqueue") => base == "/",
            ("/sys", "sysfs") | ("/sys/fs/cgroup", "cgroup2") => read_only,
            ("/etc/hosts" | "/etc/hostname" | "/etc/resolv.conf", _) => target
                .strip_prefix("/etc/")
                .is_some_and(|file| docker_identity_mount(base, file)),
            (
                "/proc/interrupts"
                | "/proc/kcore"
                | "/proc/keys"
                | "/proc/latency_stats"
                | "/proc/sched_debug"
                | "/proc/timer_list",
                "tmpfs",
            ) if base == "/null" && dev == Some(device) => true,
            (
                "/proc/bus" | "/proc/fs" | "/proc/irq" | "/proc/sys" | "/proc/sysrq-trigger",
                "proc",
            ) => read_only && target.strip_prefix("/proc") == Some(base),
            ("/proc/acpi" | "/proc/asound" | "/proc/scsi", "tmpfs") => read_only && base == "/",
            ("/sys/firmware" | "/sys/devices/virtual/powercap", "tmpfs") => read_only,
            _ => false,
        };
        if !allowed {
            return Err(format!(
                "fake provider runtime exposes an unapproved mount at {target}"
            ));
        }
    }
    if !root {
        return Err("fake provider runtime lacks a private container root filesystem".into());
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn docker_identity_mount(source: &str, file: &str) -> bool {
    let parts: Vec<_> = source.rsplitn(3, '/').collect();
    matches!(parts.as_slice(), [name, container, root]
        if *name == file && root.ends_with("/containers") && container.len() == 64
            && container.bytes().all(|byte| byte.is_ascii_hexdigit()))
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::{address, allowed_stdio, trusted_pid_root, verify_mounts, verify_restrictions};
    use ix_trace_rs::trace;

    const STATUS: &str = "NoNewPrivs:\t1\nCapEff:\t0000\nCapPrm:\t0000\nCapAmb:\t0000";

    #[trace("FR-057-AC-38")]
    #[test]
    fn fake_providers_accept_only_an_isolated_loopback_runtime() {
        assert!(verify_restrictions(STATUS, "  lo: 0 0", false).is_ok());
        assert!(verify_restrictions(STATUS, "  lo: 0 0\neth0: 0 0", true).is_err());
        assert!(verify_restrictions(STATUS, "  lo: 0 0\ntunl0: 0 0", false).is_err());
        assert!(verify_restrictions(STATUS, "  lo: 0 0\ntunl0: 0 0", true).is_ok());
        assert!(verify_restrictions(STATUS, "  eth0: 0 0", false).is_err());
        assert!(verify_restrictions(&STATUS.replace("0000", "0001"), "  lo: 0 0", false).is_err());
        assert!(verify_restrictions(&STATUS.replace("1", "0"), "  lo: 0 0", false).is_err());
        assert!(address("127.0.0.1:3030").is_ok());
        for address_text in [
            "127.0.0.1:0",
            "127.0.0.2:3030",
            "0.0.0.0:3030",
            "localhost:3030",
        ] {
            assert!(address(address_text).is_err(), "{address_text}");
        }
    }

    #[trace("FR-057-AC-38")]
    #[test]
    fn fake_provider_mount_fence_rejects_host_data_and_foreign_masks() {
        let container = "d".repeat(64);
        let mounts = format!(
            "10 1 0:10 / / rw - overlay overlay rw\n\
             11 10 0:11 / /dev rw - tmpfs tmpfs rw\n\
             12 10 0:11 /null /proc/kcore rw - tmpfs tmpfs rw\n\
             13 10 8:0 /docker/containers/{container}/hosts /etc/hosts rw - ext4 /dev/sda rw"
        );
        assert!(verify_mounts(&mounts).is_ok());
        assert!(verify_mounts(&mounts.replace("0:11 /null", "0:12 /null")).is_err());
        assert!(
            verify_mounts(
                &mounts.replace(&format!("/docker/containers/{container}"), "/home/user")
            )
            .is_err()
        );
        assert!(
            verify_mounts(&format!(
                "{mounts}\n14 10 8:0 /run /run rw - ext4 /dev/sda rw"
            ))
            .is_err()
        );
        assert!(
            verify_mounts(&format!(
                "{mounts}\n14 10 0:14 / /proc/1 ro - tmpfs tmpfs ro"
            ))
            .is_err()
        );
    }

    #[trace("FR-057-AC-38")]
    #[test]
    fn fake_provider_start_refuses_host_pid_roots_and_inherited_handles() {
        assert!(trusted_pid_root((11, 12), (11, 12), true));
        assert!(!trusted_pid_root((11, 12), (11, 12), false));
        assert!(!trusted_pid_root((11, 12), (11, 13), true));
        assert!(allowed_stdio(true, 0, true, false, Some(0)));
        assert!(!allowed_stdio(true, 0, false, true, Some(0)));
        assert!(allowed_stdio(false, 0, false, true, Some(0)));
        assert!(allowed_stdio(false, 1, false, true, Some(1)));
        assert!(!allowed_stdio(false, 1, false, true, Some(0)));
        assert!(!allowed_stdio(false, 0, false, false, Some(0)));
        assert!(!allowed_stdio(false, 3, false, true, Some(1)));
    }
}
