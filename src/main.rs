use std::iter::Peekable;
use std::str::Chars;

/*
+---+----------------------------------------------------------+
|   |             Ere Precedence (from high to low)            |
+---+----------------------------------------------------------+
| 1 | Collation-related bracket symbols | [==] [::] [..]       |
| 2 | Escaped characters                | \<special character> |
| 3 | Bracket expression                | []                   |
| 4 | Grouping                          | ()                   |
| 5 | Single-character-ERE duplication  | * + ? {m,n}          |
| 6 | Concatenation                     |                      |
| 7 | Anchoring                         | ^ $                  |
| 8 | Alternation                       | |                    |
+---+-----------------------------------+----------------------+



^(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)$

parse_expression
  - create a concat object and iterate through the below rules...

\ => parse_special
       add to concat group
[ => parse_set
       add to concat group
( => parse_group
       parse expression
       parse )
*, +, ?, {m,n} => pop last term, and wrap it in duplicating entry
       this only applied ot the previous term
       single \special char, [] grouping, or a () term...
| => the entire concat entry becomes the first expression of an or
     parse expression,
       while it ends in an or, add it or-element and keep parsing


remove the non essential parts (maching or anchors...)

((25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.){3}(25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)

concat:
  loop 3:
    or 3:
      25[0-5]
      2[0-4][0-9]
      concat:
        optional:
 [01]
        [0-9]
        optional:
 [0-9]
    .
  or 3:
    25[0-5]
    2[0-4][0-9]
    concat:
      optional:
        [01]
      [0-9]
      optional:
        [0-9]
 */

pub trait RegexElement {
    fn create_match(&self) -> String;
    // fn create_bytecode() -> String;
}

struct TestElement {
    c: char
}

impl RegexElement for TestElement {
    fn create_match(&self) -> String {
        self.c.into()
    }
}

// it's not obvious how to easily support the alternation operator...
// possibly parse_simple_expression just records everything and stops at an |,
// and then when we encounter the or, it pops the last RegexElement off the stack and wraps
// it in an Or...
// Unless it's already an OR (how to tell?) in which case it can add itself to the block?
// Do I need to transition to using enums instead of traits?

fn parse_simple_expression<'a>(mut iter: Peekable<Chars<'a>>) -> Peekable<Chars<'a>> {
}

fn parse_bracketed_expression<'a>(mut iter: Peekable<Chars<'a>>) -> Peekable<Chars<'a>> {
    while let Some(val) = iter.next() {
        // parse_simple_expression, add the result into a "bracketed_expression" element,
        // and add to result (which we don't yet have here)
        if val == ')' {
            return iter
        }
    }
    iter
}

// or should this return elements?  Such that they could be bundled into a RegexElement trait?
// eg: seeing a '(' could start a BracketedExpression element, which contains all the elements within it.
//     how to handle seeing a |, though... would need to pop the last element and wrap it in an OrElement?
fn parse<'a>(mut iter: Peekable<Chars<'a>>,
         elements: &mut Vec::< Box<dyn RegexElement>>) -> Peekable<Chars<'a>> {
    while let Some(val) = iter.next() {
        println!( "got char {}", val);
        match val {
            '(' => iter = parse_bracketed_expression(iter),
            _ => elements.push( Box::new( TestElement{ c: val } ))
        }
    }

    iter
}

fn main() {
    let regex_str =
        r#"^(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)$"#;

    // actually, this is probably better to create a parser struct, and have the
    // iterator as a member of that struct?
    let mut iter = regex_str.chars().peekable();
    let mut result = Vec::new();
    parse(iter, &mut result);

    for element in result.iter() {
        println!("  elem {}", element.create_match());
    }
}
