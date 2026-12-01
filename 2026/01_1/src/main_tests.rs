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
    example_1: "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76" => "186276",
}
