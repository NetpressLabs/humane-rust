use std::fmt::Debug;

pub trait Matcher<T: ?Sized> {
    fn matches(&self, actual: &T) -> bool;
    fn describe(&self) -> String;
}

pub struct Equal<E>(E);

pub fn equal<E>(expected: E) -> Equal<E> {
    Equal(expected)
}

impl<T: ?Sized + PartialEq<E>, E: Debug> Matcher<T> for Equal<E> {
    fn matches(&self, actual: &T) -> bool {
        actual == &self.0
    }

    fn describe(&self) -> String {
        format!("to equal {:?}", self.0)
    }
}

pub struct Expectation<'a, T: ?Sized>(&'a T);

pub fn expect<T: ?Sized>(actual: &T) -> Expectation<'_, T> {
    Expectation(actual)
}

impl<T: ?Sized + Debug> Expectation<'_, T> {
    #[track_caller]
    pub fn to(self, matcher: impl Matcher<T>) {
        if !matcher.matches(self.0) {
            panic!("expected {:?} {}", self.0, matcher.describe());
        }
    }
}
