use std::fmt;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Clock {
    hours: i32,
    minutes: i32,
}
const MINUTES_AN_HOUR: i32 = 60;
const HOURS_A_DAY: i32 = 24;

fn cycle_modulus(x: i32, i_max: i32) -> i32 {
    if x > 0 {
        return x % i_max;
    }
    ((x % i_max) + i_max) % i_max
}

fn add_hours(starting: i32, hours: i32) -> i32 {
    return cycle_modulus(starting + hours, HOURS_A_DAY);
}

impl Clock {
    pub fn new(hours: i32, minutes: i32) -> Self {
        (Clock {
            hours: add_hours(0, hours),
            minutes: 0,
        })
        .add_minutes(minutes)
    }

    pub fn add_minutes(&self, minutes: i32) -> Self {
        let hours = minutes / MINUTES_AN_HOUR;
        let remaining_minutes = minutes % MINUTES_AN_HOUR;
        let new_minutes = remaining_minutes + self.minutes;
        let mut offset = 0;
        if new_minutes < 0 {
            offset = -1;
        }
        let offset_hour = new_minutes / MINUTES_AN_HOUR;
        let final_minutes = cycle_modulus(new_minutes, MINUTES_AN_HOUR);
        let new_hours = add_hours(self.hours + offset_hour + offset, hours);
        Clock {
            hours: new_hours,
            minutes: final_minutes,
        }
    }
}

impl fmt::Display for Clock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.hours, self.minutes)
    }
}
