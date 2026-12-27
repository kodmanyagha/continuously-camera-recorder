use crate::language::t_with;
pub const CHOICES: [u64; 11] = [5, 10, 15, 20, 30, 60, 120, 180, 360, 720, 1440];

pub fn label(minutes: u64) -> String {
    match whole_hours(minutes) {
        Some(hours) => t_with("hours", &[("count", &hours.to_string())]),
        None => t_with("minutes", &[("count", &minutes.to_string())]),
    }
}

fn whole_hours(minutes: u64) -> Option<u64> {
    (minutes >= 120 && minutes.is_multiple_of(60)).then_some(minutes / 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_minutes_and_hours() {
        assert_eq!(label(60), "60 minutes");
        assert_eq!(label(1440), "24 hours");
    }
}
