use std::time::{Duration, SystemTime, UNIX_EPOCH};

use humane_rust::{TimeOptions, distance_in_time};
use rsspec::*;
use support::*;

mod support;

const MINUTE: u64 = 60;
const HOUR: u64 = 60 * MINUTE;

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
    distance_in_time(
        Some(at),
        base(),
        &TimeOptions {
            include_seconds: true,
            ..Default::default()
        },
    )
}

fn without_approximate(at: SystemTime) -> String {
    distance_in_time(
        Some(at),
        base(),
        &TimeOptions {
            approximate: false,
            ..Default::default()
        },
    )
}

fn when_none(opts: TimeOptions) -> String {
    distance_in_time(None, base(), &opts)
}

fn main() {
    rsspec::run(|_| {
        describe!("humane::distance_in_time", {
            describe!("with no options", {
                context!("just now", {
                    before_each!(result: String = with_no_options(base()));

                    it!("displays less than a minute ago", {
                        expect(result).to(equal("less than a minute ago"));
                    });
                });

                context!("45 seconds ago", {
                    before_each!(result: String = with_no_options(ago(45)));

                    it!("rounds up to 1 minute ago (past the 30-second cutoff)", {
                        expect(result).to(equal("1 minute ago"));
                    });
                });

                context!("1 minute ago", {
                    before_each!(result: String = with_no_options(ago(MINUTE)));

                    it!("displays 1 minute ago, singular", {
                        expect(result).to(equal("1 minute ago"));
                    });
                });

                context!("3 minutes ago", {
                    before_each!(result: String = with_no_options(ago(3 * MINUTE)));

                    it!("displays 3 minutes ago", {
                        expect(result).to(equal("3 minutes ago"));
                    });
                });

                context!("1 hour ago", {
                    before_each!(result: String = with_no_options(ago(HOUR)));

                    it!("displays about 1 hour ago", {
                        expect(result).to(equal("about 1 hour ago"));
                    });
                });

                context!("15 hours ago", {
                    before_each!(result: String = with_no_options(ago(15 * HOUR)));

                    it!("displays about 15 hours ago", {
                        expect(result).to(equal("about 15 hours ago"));
                    });
                });

                context!("30 hours ago", {
                    before_each!(result: String = with_no_options(ago(30 * HOUR)));

                    it!("rolls up to 1 day ago, with no about", {
                        expect(result).to(equal("1 day ago"));
                    });
                });

                context!("3 days ago", {
                    before_each!(result: String = with_no_options(ago(3 * 24 * HOUR)));

                    it!("displays 3 days ago", {
                        expect(result).to(equal("3 days ago"));
                    });
                });

                context!("45 seconds from now", {
                    before_each!(result: String = with_no_options(from_now(45)));

                    it!("rounds up to in 1 minute (past the 30-second cutoff)", {
                        expect(result).to(equal("in 1 minute"));
                    });
                });

                context!("3 minutes from now", {
                    before_each!(result: String = with_no_options(from_now(3 * MINUTE)));

                    it!("displays in 3 minutes", {
                        expect(result).to(equal("in 3 minutes"));
                    });
                });

                context!("3 hours from now", {
                    before_each!(result: String = with_no_options(from_now(3 * HOUR)));

                    it!("displays in about 3 hours", {
                        expect(result).to(equal("in about 3 hours"));
                    });
                });
            });

            describe!("with include_seconds: true", {
                context!("just now", {
                    before_each!(result: String = with_include_seconds(base()));

                    it!("displays 0 seconds ago", {
                        expect(result).to(equal("0 seconds ago"));
                    });
                });

                context!("1 second ago", {
                    before_each!(result: String = with_include_seconds(ago(1)));

                    it!("displays 1 second ago, singular", {
                        expect(result).to(equal("1 second ago"));
                    });
                });

                context!("45 seconds ago", {
                    before_each!(result: String = with_include_seconds(ago(45)));

                    it!("displays 45 seconds ago", {
                        expect(result).to(equal("45 seconds ago"));
                    });
                });

                context!("45 seconds from now", {
                    before_each!(result: String = with_include_seconds(from_now(45)));

                    it!("displays in 45 seconds", {
                        expect(result).to(equal("in 45 seconds"));
                    });
                });
            });

            describe!("with approximate: false", {
                context!("1 hour ago", {
                    before_each!(result: String = without_approximate(ago(HOUR)));

                    it!("displays the exact count, no about prefix", {
                        expect(result).to(equal("1 hour ago"));
                    });
                });

                context!("15 hours ago", {
                    before_each!(result: String = without_approximate(ago(15 * HOUR)));

                    it!("displays 15 hours ago", {
                        expect(result).to(equal("15 hours ago"));
                    });
                });
            });

            describe!("nil handling", {
                context!("when at is None and when_nil is set", {
                    before_each!(result: String = when_none(TimeOptions { when_nil: "an unknown time".into(), ..Default::default() }));

                    it!("returns when_nil without formatting", {
                        expect(result).to(equal("an unknown time"));
                    });
                });

                context!("when at is None and when_nil is left unset", {
                    before_each!(result: String = when_none(TimeOptions::default()));

                    it!("returns an empty string", {
                        expect(result).to(equal(""));
                    });
                });
            });

            // Boundary regression coverage for ActionView's distance_of_time_in_words bucket table (truncated at the "1 day" row); each context below sits on one cutoff second from that table.
            describe!("at the approximate-distance bucket table boundaries", {
                context!("with approximate: false", {
                    context!("29 seconds ago", {
                        before_each!(result: String = without_approximate(ago(29)));

                        it!("stays less than a minute", {
                            expect(result).to(equal("less than a minute ago"));
                        });
                    });

                    context!("30 seconds ago", {
                        before_each!(result: String = without_approximate(ago(30)));

                        it!("rounds up to 1 minute", {
                            expect(result).to(equal("1 minute ago"));
                        });
                    });

                    context!("89 seconds ago", {
                        before_each!(result: String = without_approximate(ago(89)));

                        it!("stays 1 minute", {
                            expect(result).to(equal("1 minute ago"));
                        });
                    });

                    context!("90 seconds ago", {
                        before_each!(result: String = without_approximate(ago(90)));

                        it!("rounds up to 2 minutes", {
                            expect(result).to(equal("2 minutes ago"));
                        });
                    });

                    context!("44 minutes 29 seconds ago", {
                        before_each!(result: String = without_approximate(ago(44 * MINUTE + 29)));

                        it!("stays 44 minutes", {
                            expect(result).to(equal("44 minutes ago"));
                        });
                    });

                    context!("44 minutes 30 seconds ago", {
                        before_each!(result: String = without_approximate(ago(44 * MINUTE + 30)));

                        it!("rounds up to 1 hour", {
                            expect(result).to(equal("1 hour ago"));
                        });
                    });

                    context!("89 minutes 29 seconds ago", {
                        before_each!(result: String = without_approximate(ago(89 * MINUTE + 29)));

                        it!("stays 1 hour", {
                            expect(result).to(equal("1 hour ago"));
                        });
                    });

                    context!("89 minutes 30 seconds ago", {
                        before_each!(result: String = without_approximate(ago(89 * MINUTE + 30)));

                        it!("rounds up to 2 hours", {
                            expect(result).to(equal("2 hours ago"));
                        });
                    });

                    context!("23 hours 59 minutes 29 seconds ago", {
                        before_each!(result: String = without_approximate(ago(23 * HOUR + 59 * MINUTE + 29)));

                        it!("stays 24 hours", {
                            expect(result).to(equal("24 hours ago"));
                        });
                    });

                    context!("23 hours 59 minutes 30 seconds ago", {
                        before_each!(result: String = without_approximate(ago(23 * HOUR + 59 * MINUTE + 30)));

                        it!("rounds up to 1 day", {
                            expect(result).to(equal("1 day ago"));
                        });
                    });
                });

                context!("with no options", {
                    context!("44 minutes 29 seconds ago", {
                        before_each!(result: String = with_no_options(ago(44 * MINUTE + 29)));

                        it!("has no about", {
                            expect(result).to(equal("44 minutes ago"));
                        });
                    });

                    context!("44 minutes 30 seconds ago", {
                        before_each!(result: String = with_no_options(ago(44 * MINUTE + 30)));

                        it!("gains about, entering the hour bucket", {
                            expect(result).to(equal("about 1 hour ago"));
                        });
                    });

                    context!("23 hours 59 minutes 29 seconds ago", {
                        before_each!(result: String = with_no_options(ago(23 * HOUR + 59 * MINUTE + 29)));

                        it!("keeps about", {
                            expect(result).to(equal("about 24 hours ago"));
                        });
                    });

                    context!("23 hours 59 minutes 30 seconds ago", {
                        before_each!(result: String = with_no_options(ago(23 * HOUR + 59 * MINUTE + 30)));

                        it!("drops about, entering the day bucket", {
                            expect(result).to(equal("1 day ago"));
                        });
                    });
                });
            });
        });
    });
}
