use super::*;

macro_rules! gen_tests {
    ($($name:ident: $input:expr => $expected:expr,)+) => {
        $(
            #[test]
            fn $name() {
                assert_eq!(solution($input), $expected);
            }
        )+
    };
}

gen_tests! {
    example_1: "rybryb" => "32",
    example_2: "vrvbvg" => "33",
    example_3: "groovyyoyo" => "55",
    example_4: "roygbvroygbvroygbv" => "103",
}
