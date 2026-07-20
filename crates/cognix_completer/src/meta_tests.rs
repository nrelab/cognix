use super::*;

/*
0 1 2 3 4 5
c o g n i x
-----------
0         6  << the span for the string "cognix" is (0, 6)

Spanned {
    item: String::from("cognix"),  << cognix string
    span: Span::new(0, 6)         << span
}

or >> String::from("cognix").spanned(Span::new(0, 6))        */
fn cognix() -> Spanned<String> {
    String::from("cognix").spanned(Span::new(0, 6))
}

fn empty() -> Spanned<String> {
    String::new().spanned_unknown()
}

#[test]
fn knows_distances() {
    assert_eq!(cognix().span.distance(), 6);
    assert_eq!(empty().span.distance(), 0);
}
