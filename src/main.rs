use pest::Parser;
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "./grammar.pest"]
pub struct Grammar;


pub fn main() -> anyhow::Result<()> {
    let got: pest::iterators::Pairs<'_, Rule> = Grammar::parse(Rule::record, "-273.45,-15\n123,8.7\n")?;
    println!("{:?}", got);

    Ok(())
}

//Results:
// [Pair { rule: field, span: Span { str: "-273.45", start: 0, end: 7 }, inner: [] }]
// [Pair { rule: file, span: Span { str: "-273.45,-15\n123,8.7\n", start: 0, end: 20 }, inner: [Pair { rule: record, span: Span { str: "-273.45,-15", start: 0, end: 11 }, inner: [Pair { rule: field, span: Span { str: "-273.45", start: 0, end: 7 }, inner: [] }, Pair { rule: field, span: Span { str: "-15", start: 8, end: 11 }, inner: [] }] }, Pair { rule: record, span: Span { str: "123,8.7", start: 12, end: 19 }, inner: [Pair { rule: field, span: Span { str: "123", start: 12, end: 15 }, inner: [] }, Pair { rule: field, span: Span { str: "8.7", start: 16, end: 19 }, inner: [] }] }, Pair { rule: EOI, span: Span { str: "", start: 20, end: 20 }, inner: [] }] }]
// [Pair { rule: record, span: Span { str: "-273.45,-15", start: 0, end: 11 }, inner: [Pair { rule: field, span: Span { str: "-273.45", start: 0, end: 7 }, inner: [] }, Pair { rule: field, span: Span { str: "-15", start: 8, end: 11 }, inner: [] }] }]
