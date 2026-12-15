pub const DEFAULT_TARGET_HOURS: f64 = 40.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Calculation {
    pub total: f64,
    pub difference: f64,
    pub suggested_hours: Vec<f64>,
    pub adjustments: Vec<f64>,
}

fn round_quarter_hour(value: f64) -> f64 {
    (value * 4.0).round() / 4.0
}

pub fn calculate(hours: &[f64], target_hours: f64) -> Calculation {
    let active_hours: Vec<f64> = hours.iter().copied().filter(|value| *value > 0.0).collect();
    let day_count = active_hours.len();
    let total = active_hours.iter().sum();
    let difference = round_quarter_hour(target_hours - total);

    let suggested_hours = if day_count == 0 {
        Vec::new()
    } else {
        let suggested = round_quarter_hour(target_hours / day_count as f64);
        active_hours.iter().map(|_| suggested).collect()
    };

    let mut suggested_iter = suggested_hours.iter();
    let adjustments = hours
        .iter()
        .map(|value| {
            if *value <= 0.0 {
                0.0
            } else {
                round_quarter_hour(*suggested_iter.next().unwrap_or(&0.0) - *value)
            }
        })
        .collect();

    Calculation {
        total: round_quarter_hour(total),
        difference,
        suggested_hours,
        adjustments,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn balanced_week() {
        let result = calculate(&[8.0, 8.0, 8.0, 8.0, 8.0, 0.0, 0.0], 40.0);
        assert_eq!(result.total, 40.0);
        assert_eq!(result.difference, 0.0);
        assert_eq!(result.suggested_hours, vec![8.0; 5]);
        assert_eq!(result.adjustments, vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn underfilled_week() {
        let result = calculate(&[0.0, 8.0, 8.0, 8.0, 7.0, 7.0, 0.0], 40.0);
        assert_eq!(result.total, 38.0);
        assert_eq!(result.difference, 2.0);
        assert_eq!(result.suggested_hours, vec![8.0; 5]);
        assert_eq!(result.adjustments, vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0]);
    }

    #[test]
    fn disabled_days() {
        let result = calculate(&[-1.0, 8.0, -1.0, 8.0, -1.0, 8.0, 8.0], 40.0);
        assert_eq!(result.total, 32.0);
        assert_eq!(result.difference, 8.0);
        assert_eq!(result.suggested_hours, vec![10.0, 10.0, 10.0, 10.0]);
        assert_eq!(result.adjustments, vec![0.0, 2.0, 0.0, 2.0, 0.0, 2.0, 2.0]);
    }
}
