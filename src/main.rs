use sysinfo::{Disks, System};

const GB: f64 = 1024.0 * 1024.0 * 1024.0;

// --- Given: findings + scoring (do not change) ------------------------------
struct Findings {
    mem_load: u64,
    disk_used_pct: f64,
}

fn compute_score(f: &Findings) -> i32 {
    let mut score: i32 = 100;
    if f.mem_load > 85 {
        score -= 25;
    } else if f.mem_load > 70 {
        score -= 10;
    }
    if f.disk_used_pct > 90.0 {
        score -= 25;
    } else if f.disk_used_pct > 75.0 {
        score -= 10;
    }
    if score < 0 {
        score = 0;
    }
    score
}

fn rating(score: i32) -> &'static str {
    if score >= 85 {
        "GOOD"
    } else if score >= 60 {
        "FAIR"
    } else {
        "POOR"
    }
}

fn main() {
    println!("==== PerfReport (Rust) ====");
    let sys = System::new_all();
    println!("Logical processors : {}", sys.cpus().len());

    let total = sys.total_memory();
    let available = sys.available_memory();
    let mem_load = (sys.used_memory() * 100).checked_div(total).unwrap_or(0);
    println!("Memory total (GB)  : {:.2}", total as f64 / GB);
    println!("Memory free  (GB)  : {:.2}", available as f64 / GB);
    println!("Memory in use (%)  : {}", mem_load);
    println!("Uptime (minutes)   : {}", System::uptime() / 60);

    let disks = Disks::new_with_refreshed_list();
    let root = if cfg!(windows) { r"C:\" } else { "/" };
    let disk = disks
        .list()
        .iter()
        .find(|d| d.mount_point() == std::path::Path::new(root))
        .or_else(|| disks.list().first());
    let mut disk_used_pct = 0.0;
    if let Some(disk) = disk {
        let total = disk.total_space();
        let free = disk.available_space();
        if total > 0 {
            disk_used_pct = 100.0 * total.saturating_sub(free) as f64 / total as f64;
        }
        println!("Disk mount         : {}", disk.mount_point().display());
        println!("Disk total (GB)    : {:.2}", total as f64 / GB);
        println!("Disk free  (GB)    : {:.2}", free as f64 / GB);
        println!("Disk used (%)      : {:.2}", disk_used_pct);
    } else {
        println!("Disk               : unavailable");
    }
    let score = compute_score(&Findings {
        mem_load,
        disk_used_pct,
    });
    println!("Efficiency score   : {} / 100 ({})", score, rating(score));
    println!("Done.");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn score(mem_load: u64, disk_used_pct: f64) -> i32 {
        compute_score(&Findings {
            mem_load,
            disk_used_pct,
        })
    }

    #[test]
    fn memory_thresholds() {
        assert_eq!(score(70, 0.0), 100);
        assert_eq!(score(71, 0.0), 90);
        assert_eq!(score(85, 0.0), 90);
        assert_eq!(score(86, 0.0), 75);
    }

    #[test]
    fn disk_thresholds() {
        assert_eq!(score(0, 75.0), 100);
        assert_eq!(score(0, 75.1), 90);
        assert_eq!(score(0, 90.0), 90);
        assert_eq!(score(0, 90.1), 75);
    }

    #[test]
    fn deductions_add_together() {
        assert_eq!(score(80, 80.0), 80);
        assert_eq!(score(99, 99.0), 50);
    }

    #[test]
    fn rating_boundaries() {
        assert_eq!(rating(85), "GOOD");
        assert_eq!(rating(84), "FAIR");
        assert_eq!(rating(60), "FAIR");
        assert_eq!(rating(59), "POOR");
    }
}
