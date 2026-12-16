use humane_rust::human_size;
use rsspec::*;
use support::*;

mod support;

fn main() {
    rsspec::run(|_| {
        describe!("humane::human_size", {
            context!("with 0 bytes", {
                before_each!(result: String = human_size(0));

                it!("formats as Zero KB", {
                    expect(result).to(equal("Zero KB"));
                });
            });

            context!("with 1 byte", {
                before_each!(result: String = human_size(1));

                it!("spells out the singular unit", {
                    expect(result).to(equal("1 byte"));
                });
            });

            context!("with a small byte count", {
                before_each!(result: String = human_size(7));

                it!("spells out bytes", {
                    expect(result).to(equal("7 bytes"));
                });
            });

            context!("with 999 bytes", {
                before_each!(result: String = human_size(999));

                it!("stays in bytes", {
                    expect(result).to(equal("999 bytes"));
                });
            });

            context!("with 79992 bytes", {
                before_each!(result: String = human_size(79_992));

                it!("formats as 80 KB", {
                    expect(result).to(equal("80 KB"));
                });
            });

            context!("with a real file's byte count", {
                before_each!(result: String = human_size(225_935));

                it!("formats as 226 KB", {
                    expect(result).to(equal("226 KB"));
                });
            });

            context!("with 500000 bytes", {
                before_each!(result: String = human_size(500_000));

                it!("formats as 500 KB", {
                    expect(result).to(equal("500 KB"));
                });
            });

            context!("with a single-digit megabyte value", {
                before_each!(result: String = human_size(1_500_000));

                it!("shows one decimal place, trailing zero trimmed", {
                    expect(result).to(equal("1.5 MB"));
                });
            });

            context!("with a gigabyte-scale value", {
                before_each!(result: String = human_size(5_240_000_000));

                it!("shows two decimal places", {
                    expect(result).to(equal("5.24 GB"));
                });
            });

            context!("with a value that lands on an exact unit", {
                before_each!(result: String = human_size(2_000_000));

                it!("trims both trailing decimal digits", {
                    expect(result).to(equal("2 MB"));
                });
            });

            context!("with a kilobyte value under 10", {
                before_each!(result: String = human_size(1_234));

                it!("rounds to whole kilobytes", {
                    expect(result).to(equal("1 KB"));
                });
            });

            context!("with a kilobyte value that has a fraction", {
                before_each!(result: String = human_size(2_579));

                it!("rounds to the nearest kilobyte", {
                    expect(result).to(equal("3 KB"));
                });
            });

            context!("with a megabyte value under 10", {
                before_each!(result: String = human_size(4_132_383));

                it!("shows one decimal place, not two", {
                    expect(result).to(equal("4.1 MB"));
                });
            });

            context!("with a megabyte value whose second decimal would round", {
                before_each!(result: String = human_size(5_243_887));

                it!("drops the second decimal place", {
                    expect(result).to(equal("5.2 MB"));
                });
            });

            context!("with a megabyte value at 100 or more", {
                before_each!(result: String = human_size(123_456_789));

                it!("still shows one decimal place", {
                    expect(result).to(equal("123.5 MB"));
                });
            });

            context!("with a gigabyte value at 10 or more", {
                before_each!(result: String = human_size(12_345_678_901));

                it!("still shows two decimal places", {
                    expect(result).to(equal("12.35 GB"));
                });
            });

            context!("with a terabyte value", {
                before_each!(result: String = human_size(1_234_567_890_123));

                it!("shows two decimal places", {
                    expect(result).to(equal("1.23 TB"));
                });
            });

            context!("when rounding reaches 1000 of a unit", {
                context!("just below the kilobyte limit", {
                    before_each!(result: String = human_size(999_499));

                    it!("stays in KB", {
                        expect(result).to(equal("999 KB"));
                    });
                });

                context!("with 999999 bytes", {
                    before_each!(result: String = human_size(999_999));

                    it!("moves up to MB", {
                        expect(result).to(equal("1 MB"));
                    });
                });

                context!("just below the megabyte limit", {
                    before_each!(result: String = human_size(999_949_999));

                    it!("stays in MB", {
                        expect(result).to(equal("999.9 MB"));
                    });
                });

                context!("with 999960000 bytes", {
                    before_each!(result: String = human_size(999_960_000));

                    it!("moves up to GB", {
                        expect(result).to(equal("1 GB"));
                    });
                });

                context!("with 999995000000 bytes", {
                    before_each!(result: String = human_size(999_995_000_000));

                    it!("moves up to TB", {
                        expect(result).to(equal("1 TB"));
                    });
                });
            });
        });
    });
}
