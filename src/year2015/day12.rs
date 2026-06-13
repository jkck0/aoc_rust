use std::collections::HashMap;

#[derive(Debug, PartialEq, Eq)]
pub enum JSON<'a> {
    Object(HashMap<&'a str, JSON<'a>>),
    Array(Vec<JSON<'a>>),
    Number(i32),
    String(&'a str),
}

impl<'a> JSON<'a> {
    pub fn parse(data: &'a str) -> Self {
        let mut parser = JSONParser::new(data);
        parser.parse_entity()
    }
}
struct JSONParser<'a> {
    data: &'a [u8], // fuck unicode
    idx: usize,
}

impl<'a> JSONParser<'a> {
    pub fn new(data: &'a str) -> Self {
        Self {
            data: data.as_bytes(),
            idx: 0,
        }
    }

    pub fn next(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.idx += 1;

        Some(ch)
    }

    pub fn peek(&self) -> Option<char> {
        self.data.get(self.idx).map(|&b| b as char)
    }

    pub fn parse_entity(&mut self) -> JSON<'a> {
        let ch = self.peek().unwrap();
        if ch == '{' {
            self.parse_object()
        } else if ch == '[' {
            self.parse_array()
        } else if ch == '"' {
            self.parse_string()
        } else if ch.is_ascii_digit() || ch == '-' {
            self.parse_number()
        } else {
            unreachable!()
        }
    }

    fn parse_object(&mut self) -> JSON<'a> {
        assert_eq!(self.next(), Some('{'));

        let mut map = HashMap::new();
        while let Some(ch) = self.peek()
            && ch != '}'
        {
            let key = self.parse_str();
            assert_eq!(self.next(), Some(':'));
            let val = self.parse_entity();

            map.insert(key, val);

            if self.peek() == Some(',') {
                self.next();
            }
        }
        assert_eq!(self.next(), Some('}'));

        JSON::Object(map)
    }

    fn parse_array(&mut self) -> JSON<'a> {
        assert_eq!(self.next(), Some('['));

        let mut vec = Vec::new();
        while let Some(ch) = self.peek()
            && ch != ']'
        {
            vec.push(self.parse_entity());

            if self.peek() == Some(',') {
                self.next();
            }
        }
        assert_eq!(self.next(), Some(']'));

        JSON::Array(vec)
    }

    fn parse_string(&mut self) -> JSON<'a> {
        JSON::String(self.parse_str())
    }

    fn parse_str(&mut self) -> &'a str {
        assert_eq!(self.next(), Some('"'));
        let start_idx = self.idx;

        while let Some(ch) = self.next()
            && ch != '"'
        {}

        str::from_utf8(&self.data[start_idx..self.idx - 1]).unwrap()
    }

    fn parse_number(&mut self) -> JSON<'a> {
        assert!(
            self.peek()
                .is_some_and(|ch| ch.is_ascii_digit() || ch == '-')
        );

        let sign = if self.peek() == Some('-') {
            self.next();
            -1
        } else {
            1
        };
        let mut val = 0;

        while let Some(ch) = self.peek()
            && ch.is_ascii_digit()
        {
            val *= 10;
            val += ch.to_digit(10).unwrap() as i32;

            self.next();
        }

        JSON::Number(val * sign)
    }
}

pub fn parse<'a>(data: &'a str) -> JSON<'a> {
    JSON::parse(data)
}

pub fn part1(input: &JSON) -> i32 {
    fn count_nums(entity: &JSON) -> i32 {
        match entity {
            JSON::Object(map) => map.values().map(|val| count_nums(val)).sum(),
            JSON::Array(vec) => vec.iter().map(|val| count_nums(val)).sum(),
            JSON::Number(x) => *x,
            JSON::String(_) => 0,
        }
    }

    count_nums(input)
}

pub fn part2(input: &JSON) -> i32 {
    fn count_nums(entity: &JSON) -> i32 {
        match entity {
            JSON::Object(map) => {
                if map.values().any(|val| val == &JSON::String("red")) {
                    0
                } else {
                    map.values().map(|val| count_nums(val)).sum()
                }
            }
            JSON::Array(vec) => vec.iter().map(|val| count_nums(val)).sum(),
            JSON::Number(x) => *x,
            JSON::String(_) => 0,
        }
    }

    count_nums(input)
}
