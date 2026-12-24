use money::{Amount, Currency};

fn eur(units: i64) -> Amount {
  Amount::new(units, Currency::Eur)
}

fn units(amounts: Vec<Amount>) -> Vec<i64> {
  amounts.into_iter().map(|amount| amount.units).collect()
}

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
  adds: eur(150) + eur(275) => eur(425);
  adds_zero: eur(150) + eur(0) => eur(150);
  adds_a_negative: eur(150) + eur(-200) => eur(-50);
  subtracts: eur(500) - eur(120) => eur(380);
  subtracts_below_zero: eur(1) - eur(3) => eur(-2);
  negates: -eur(9) => eur(-9);
  negates_twice: -(-eur(9)) => eur(9);
  zero_is_zero: Amount::zero(Currency::Eur) => eur(0);
  times_three: eur(333).times(3) => eur(999);
  times_zero: eur(333).times(0) => eur(0);
  times_a_negative: eur(-5).times(4) => eur(-20);
  zero_is_not_negative: eur(0).is_negative() => false;
  a_debt_is_negative: eur(-1).is_negative() => true;
  share_of_1000_at_1900: eur(1000).share(1900) => eur(190);
  share_of_1001_at_1900: eur(1001).share(1900) => eur(190);
  share_of_999_at_1900: eur(999).share(1900) => eur(190);
  share_of_5_at_1000: eur(5).share(1000) => eur(1);
  share_of_4_at_1000: eur(4).share(1000) => eur(0);
  share_of_minus_5_at_1000: eur(-5).share(1000) => eur(-1);
  share_of_minus_4_at_1000: eur(-4).share(1000) => eur(0);
  share_of_10000_at_75: eur(10000).share(75) => eur(75);
  share_of_10000_at_0: eur(10000).share(0) => eur(0);
  share_of_12345_at_10000: eur(12345).share(10000) => eur(12345);
  share_of_33_at_5000: eur(33).share(5000) => eur(17);
  share_of_100_at_250: eur(100).share(250) => eur(3);
  split_100_into_3: units(eur(100).split(3)) => [34, 33, 33];
  split_100_into_4: units(eur(100).split(4)) => [25, 25, 25, 25];
  split_1_into_3: units(eur(1).split(3)) => [1, 0, 0];
  split_0_into_2: units(eur(0).split(2)) => [0, 0];
  split_101_into_2: units(eur(101).split(2)) => [51, 50];
  split_7_into_7: units(eur(7).split(7)) => [1, 1, 1, 1, 1, 1, 1];
  split_1000_into_6: units(eur(1000).split(6))
    => [167, 167, 167, 167, 166, 166];
}

#[test]
#[should_panic(expected = "the currencies differ")]
fn different_currencies_do_not_add_up() {
  let _ = eur(1) + Amount::new(1, Currency::Usd);
}
