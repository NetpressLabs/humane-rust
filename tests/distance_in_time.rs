use std::time::{Duration, SystemTime, UNIX_EPOCH};

use humane_rust::{TimeOptions, distance_in_time};
use rsspec::*;

fn base() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_783_512_000)
}

fn ago(secs: u64) -> SystemTime {
    base() - Duration::from_secs(secs)
}

fn from_now(secs: u64) -> SystemTime {
    base() + Duration::from_secs(secs)
}

fn with_no_options(at: SystemTime) -> String {
    distance_in_time(Some(at), base(), &TimeOptions::default())
}

fn with_include_seconds(at: SystemTime) -> String {
    let opts = TimeOptions { include_seconds: true, ..Default::default() };
    distance_in_time(Some(at), base(), &opts)
}

fn main() {
    rsspec::run(|_| {
        describe!("humane::distance_in_time", {
            describe!("with no options", {
                context!("just now", {
                    before_each!(result: String = with_no_options(base()));

                    it!("displays less than a minute ago", {
                        assert_eq!(*result, "less than a minute ago");
                    });
                });

                context!("45 seconds ago", {
                    before_each!(result: String = with_no_options(ago(45)));

                    it!("rounds up to 1 minute ago (past the 30-second cutoff)", {
                        assert_eq!(*result, "1 minute ago");
                    });
                });

                context!("3 minutes ago", {
                    before_each!(result: String = with_no_options(ago(3 * 60)));

                    it!("displays 3 minutes ago", {
                        assert_eq!(*result, "3 minutes ago");
                    });
                });

                context!("1 hour ago", {
                    before_each!(result: String = with_no_options(ago(60 * 60)));

                    it!("displays about 1 hour ago", {
                        assert_eq!(*result, "about 1 hour ago");
                    });
                });

                context!("3 hours from now", {
                    before_each!(result: String = with_no_options(from_now(3 * 60 * 60)));

                    it!("displays in about 3 hours", {
                        assert_eq!(*result, "in about 3 hours");
                    });
                });
            });

            describe!("with include_seconds: true", {
                context!("45 seconds ago", {
                    before_each!(result: String = with_include_seconds(ago(45)));

                    it!("displays 45 seconds ago", {
                        assert_eq!(*result, "45 seconds ago");
                    });
                });
            });

            describe!("when at is None", {
                context!("with a when_nil fallback", {
                    before_each!(opts: TimeOptions = TimeOptions { when_nil: "never".into(), ..Default::default() });

                    it!("returns the fallback", {
                        assert_eq!(distance_in_time(None, base(), opts), "never");
                    });
                });
            });
        });
    });
}
