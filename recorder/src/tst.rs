macro_rules! with2 {
  {$x:ident: $($fields:tt)*} => {
    {
      let mut y = $x;
      with2![y; $($fields)*];
      y
    }
  };
  [$y:ident; $field:ident$(, $($next:tt)*)?] => {
      $y.$field = $field;
      $(with2![$y; $($next)*])?
  };
  [$y:ident; $($fields:ident).* = $val: expr$(, $($next:tt)*)?] => {
      $y$(.$fields)* = $val;
      $(with2![$y; $($next)*])?
  };
  [$y:ident;] => {}
}

struct X {
    b: i32,
    c: i32,
}

fn a() -> X {
    let b = 42;
    let x = X { b: 3, c: 4 };
    with2!(x: b, c=34,)
}
