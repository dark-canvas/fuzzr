use std::iter::Peekable;
use std::str::Chars;

/*

fuzzr: generate strings that would match an arbitrary regex

The following table of precedence is used when creating matching 
strings:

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

Not yet implemented but, ultimately, it might be worth compiling 
the RegexElement tree to bytecode.

Source:
  ^(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)$

Sample byte code:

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

const ZERO: u8 = '0' as u8;
const MAX_REPEAT: usize = 4;

pub trait RegexElement {
    fn create_match(&self) -> String;
    // fn create_bytecode() -> String;
}

struct ConcatElement {
  elements: Vec::<Box <dyn RegexElement> >,
}

struct ZeroOrMoreElement {
  element: Box <dyn RegexElement>,
}

struct OneOrMoreElement {
  element: Box <dyn RegexElement>,
}

struct OptionalElement{
  element: Box <dyn RegexElement>,
}

struct SetElement {
  chars: String
}

struct RepeatElement {
  lower: usize,
  upper: usize,
  element: Box<dyn RegexElement>,
}

struct OrElement {
  elements: Vec::< Box <dyn RegexElement> >,
}

struct SingleElement {
    c: char
}

impl ConcatElement {
  pub fn new() -> Self {
    ConcatElement{ elements: Vec::new() }
  }

  pub fn add(&mut self, element: Box<dyn RegexElement>) {
    self.elements.push(element);
  }

  pub fn pop(&mut self) -> Box<dyn RegexElement> {
    self.elements.pop().unwrap()
  }

  pub fn pop_all(&mut self) -> Vec::<Box <dyn RegexElement> > {
    let result: Vec<_> = self.elements.drain(..).collect();
    result
  }
}

impl OrElement {
  pub fn new(first: Box< dyn RegexElement > ) -> Self {
    let mut result = OrElement{ elements: Vec::new() };
    result.elements.push(first);
    result
  }

  pub fn add(&mut self, elem: Box< dyn RegexElement > ) {
    self.elements.push(elem);
  }
}

impl ZeroOrMoreElement {
  fn new( elem: Box< dyn RegexElement > ) -> Self {
    ZeroOrMoreElement{ element: elem }
  }
}

impl OneOrMoreElement{
  fn new( elem: Box< dyn RegexElement > ) -> Self {
    OneOrMoreElement{ element: elem }
  }
}

impl OptionalElement {
  fn new( elem: Box< dyn RegexElement > ) -> Self {
    OptionalElement{ element: elem }
  }
}

impl RegexElement for  ConcatElement {
  fn create_match(&self) -> String {
    let mut result = String::new();
    for elem in &self.elements {
      result.push_str(&elem.create_match());
    }
    result
  }
}

impl RegexElement for ZeroOrMoreElement {
  fn create_match(&self) -> String {
    let mut result = String::new();
    let iters = rand::random::<f64>() * MAX_REPEAT as f64;
    for _ in 0..iters as usize {
      result.push_str(&self.element.create_match());
    }
    result
  }
}

impl RegexElement for OneOrMoreElement {
  fn create_match(&self) -> String {
    let mut result = String::new();
    let iters = rand::random::<f64>() * (MAX_REPEAT-1) as f64 + 1.0;
    for _ in 0..iters as usize {
      result.push_str(&self.element.create_match());
    }
    result
  }
}

impl RegexElement for OptionalElement{
  fn create_match(&self) -> String {
    if rand::random() { 
      self.element.create_match()
    }
    else {
      "".to_owned()
    }
  }
}

impl RegexElement for SetElement {
  fn create_match(&self) -> String {
    let index = rand::random::<f64>() * self.chars.len() as f64;
    self.chars.chars().nth(index as usize).unwrap().into()
  }
}

impl RegexElement for OrElement {
  fn create_match(&self) -> String {
    let which = rand::random::<f64>() * self.elements.len() as f64;

    self.elements[which as usize].create_match()
  }
}

impl RegexElement for RepeatElement {
  fn create_match(&self) -> String {
    let mut result = String::new();

    let mut repeats = self.lower;
    if self.lower != self.upper {
      let delta = (self.upper - self.lower) as f64 * rand::random::<f64>();
      repeats += delta as usize;
    }

    for _ in 0..repeats {
      result.push_str(&self.element.create_match())
    }
    result
  }
}

impl RegexElement for SingleElement {
    fn create_match(&self) -> String {
        self.c.into()
    }
}

fn parse_special(iter: &mut Peekable<Chars<'_>>) -> SingleElement {
  // Parse these variants... \n, \t, \007
  parse_expected('\\', iter);
  let c = iter.next().unwrap(); 
  match  c {
    'n' => SingleElement{c : '\n' },
    't' => SingleElement{c : '\t' },
    '.' => SingleElement{c : '.' },
    '0' | '1' | '2' | '3' | '4' | '5' | '6' | '7' => {
      let mut value = c as u8 - ZERO;
      let next = iter.next().unwrap() as u8 - ZERO;
      value = value * 8 + next;
      let last = iter.next().unwrap() as u8 - ZERO;
      value = value * 8 + next;
      SingleElement{c: value as char}
    }
    _ => panic!("Unexpected escape sequence \\{}", c)
  }
}

fn parse_set(iter: &mut Peekable<Chars<'_>>) -> SetElement {
  let mut possible_chars = String::new();

  parse_expected('[', iter);
  while iter.peek() != Some(&']') {
    let c = iter.next().unwrap(); 
    match c {
      '-' => {
        let last_char = possible_chars.chars().last().unwrap();
        for n in last_char..c { // TODO: confirm if this is correct
          possible_chars.push(n);
        }
      }
      _ => possible_chars.push(c),
    }
  }
  parse_expected(']', iter);

  SetElement{chars: possible_chars}
}

fn parse_repeat(elem: Box< dyn RegexElement >, iter: &mut Peekable<Chars<'_>>) -> RepeatElement {
  parse_expected('{', iter);
  let lower = parse_number(iter);
  match iter.next().unwrap() {
    ',' => {
      let upper = parse_number(iter);
      parse_expected('}', iter);
      RepeatElement{ lower: lower, upper: upper, element: elem }
    },
    '}' => RepeatElement{ lower: lower, upper: lower, element: elem},
    x => { panic!("Unexpected character in repeat ({}), expecing , or }}", x); }
  }
}

fn parse_bracketed(iter: &mut Peekable<Chars<'_>> ) -> Box< dyn RegexElement > {
  parse_expected('(', iter);
  // just ignore these for now
  if parse_optional('?', iter) {
    parse_expected_one_of(":=!", iter)
  }
  let result = parse(iter);
  parse_expected(')', iter);
  result
}

// or should this return elements?  Such that they could be bundled into a RegexElement trait?
// eg: seeing a '(' could start a BracketedExpression element, which contains all the elements within it.
//     how to handle seeing a |, though... would need to pop the last element and wrap it in an OrElement?
fn parse_term<'a>(iter: &mut Peekable<Chars<'a>> ) -> Box< dyn RegexElement > {
    let mut concat_elem = ConcatElement::new();

    while iter.peek() != None {
      let val = *(iter.peek().unwrap());
      
      let next: Box< dyn RegexElement > = match val {
        '\\' => Box::new( parse_special(iter) ),
        '['  => Box::new( parse_set(iter) ),
        '*'  => {
          parse_expected('*', iter);
          Box::new( ZeroOrMoreElement::new( concat_elem.pop() ) )
        },
        '+'  => {
          parse_expected('+', iter);
          Box::new( OneOrMoreElement::new( concat_elem.pop() ) )
        },
        '?'  => {
          parse_expected('?', iter);
          Box::new( OptionalElement::new( concat_elem.pop() ) )
        },
        '{'  => Box::new( parse_repeat( concat_elem.pop(), iter ) ),
        '('  => parse_bracketed(iter),
        ')' | '|' => break,
        '^' | '$' => {
          iter.next();
          continue; // ignore these
        },
        _   => {
          iter.next(); // consume it
          Box::new( SingleElement{ c: val } )
        },
      };
      concat_elem.add(next);
    }

    Box::new(concat_elem)
}

fn parse_expected<'a>(exp: char, iter: &mut Peekable<Chars<'a>>) {
  let c = iter.next().unwrap();

  assert_eq!(c, exp);
}

fn parse_optional<'a>(opt: char, iter: &mut Peekable<Chars<'a>>) -> bool {
  if let Some(&opt) = iter.peek() {
    iter.next();
    return true
  }
  false
}

fn parse_expected_one_of<'a>(chars: &'static str, iter: &mut Peekable<Chars<'a>>) {
  let c = iter.next().unwrap();

  assert_ne!(chars.find(c), None);
}

fn is_digit(c: char) -> bool {
  c >= '0' && c <= '9'
}

fn parse_number<'a>(iter: &mut Peekable<Chars<'a>>) -> usize {
  let mut result: usize = 0;

  let mut peek = iter.peek();
  while let Some(n) = peek {
    if is_digit(*n) {
      result *= 10;
      result += *n as usize - '0' as usize;

      iter.next(); // consume it
      peek = iter.peek(); // and peek at the next
    }
    else 
    {
      break;
    }
  }
  result
}

fn parse<'a>(iter: &mut Peekable<Chars<'a>>) -> Box< dyn RegexElement > {
  let term = parse_term(iter);
  if let Some(&'|') = iter.peek() {
    let mut or_elem = OrElement::new(term);
    while Some(&'|') == iter.peek() {
      parse_expected('|', iter);
      let other = parse_term(iter);
      or_elem.add(other)
    }
    return Box::new(or_elem);
  }
  else 
  {
    return term;
  }
}

fn main() {
    let regex_str =
        r#"^(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)$"#;

    // actually, this is probably better to create a parser struct, and have the
    // iterator as a member of that struct?
    let mut iter = regex_str.chars().peekable();
    let result = parse(&mut iter);

    for _ in 0..10 {
      println!("{}", result.create_match());
    }
}
