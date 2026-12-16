use std::time::{Duration, SystemTime};

use humane_rust::{TimeOptions, time_ago};
use rsspec::*;
use support::*;

mod support;

fn main() {
    rsspec::run(|_| {
        describe!("humane::time_ago", {
            context!("just now", {
                before_each!(result: String = time_ago(SystemTime::now(), &TimeOptions::default()));

                it!("displays less than a minute ago", {
                    expect(result).to(equal("less than a minute ago"));
                });
            });

            context!("3 minutes ago", {
                before_each!(result: String = time_ago(SystemTime::now() - Duration::from_secs(3 * 60), &TimeOptions::default()));

                it!(
                    "forwards to distance_in_time with SystemTime::now() as relative_to",
                    {
                        expect(result).to(equal("3 minutes ago"));
                    }
                );
            });
        });
    });
}
