use nom::character::complete::multispace0;
use nom::combinator::value;
use nom::{IResult, Parser};

fn eat_whitespace(data: &str) -> IResult<&str, ()> {
    value((), multispace0).parse(data)
}

pub(crate) fn assert_no_data_left(data: &str) {
    let (remaining, _) = eat_whitespace(data).expect("Unable to parse data left");
    assert_eq!(remaining.len(), 0, "Data left: {remaining:?}");
}
