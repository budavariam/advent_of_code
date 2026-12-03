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
    example_1: "obbvb" => "16",
    example_2: "roygbv" => "11",
    example_3: "vbgyor" => "30",
    example_4: "vvvvvv" => "35",
}
