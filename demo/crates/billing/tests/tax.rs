use billing::tax::points;

/// Makes one test of each line.
macro_rules! cases {
  ($($name:ident: $actual:expr => $expected:expr;)*) => {
    $(
      #[test]
      fn $name() {
        assert_eq!($actual, $expected);
      }
    )*
  };
}

cases! {
  germany: points("DE") => 1900;
  france: points("FR") => 2000;
  austria: points("AT") => 2000;
  spain: points("ES") => 2100;
  netherlands: points("NL") => 2100;
  italy: points("IT") => 2200;
  sweden: points("SE") => 2500;
  denmark: points("DK") => 2500;
  japan: points("JP") => 1000;
  elsewhere: points("US") => 0;
}
