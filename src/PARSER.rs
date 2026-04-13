use std::collections::HashMap;

#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    Annotation(String),
    Keyword(String),
    Text(String),
    Error(String),
    EOF,
}

pub struct Lexer {
    input: Vec<char>,
    position: usize,
    read_position: usize,
    ch: char,
}

impl Lexer {
    pub fn new(input: String) -> Self {
        let mut l = Lexer {
            input: input.chars().collect(),
            position: 0,
            read_position: 0,
            ch: '\0',
        };
        l.read_char();
        l
    }

    pub fn read_char(&mut self) {
        if self.read_position >= self.input.len() {
            self.ch = '\0';
        } else {
            self.ch = self.input[self.read_position];
        }
        self.position = self.read_position;
        self.read_position += 1;
    }

    fn skip_whitespace(&mut self) {
        while self.ch.is_whitespace() {
            self.read_char();
        }
    }

    fn read_annotation(&mut self) -> Token {
        let start = self.position;
        self.read_char();
        while self.ch.is_alphanumeric() {
            self.read_char();
        }
        let lexeme: String = self.input[start..self.position].iter().collect();
        let normalized = lexeme.to_uppercase();

        match normalized.as_str() {
            "#HAI" | "#KBYE" | "#OBTW" | "#TLDR" | "#MAEK" | 
            "#GIMMEH" | "#MKAY" | "#OIC" | "#IHAZ" | "#ITIZ" | "#LEMMESEE" => {
                Token::Annotation(normalized)
            }
            _ => Token::Error(format!("Invalid annotation: {}", lexeme)),
        }
    }

    fn read_until_annotation(&mut self) -> String {
        let start = self.position;
        while self.ch != '#' && self.ch != '\0' {
            self.read_char();
        }
        self.input[start..self.position].iter().collect()
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace();
        match self.ch {
            '\0' => Token::EOF,
            '#' => self.read_annotation(),
            c if c.is_alphabetic() => {
                let start = self.position;
                while self.ch.is_alphanumeric() { self.read_char(); }
                let ident: String = self.input[start..self.position].iter().collect();
                let normalized = ident.to_uppercase();
                match normalized.as_str() {
                    "HEAD" | "TITLE" | "PARAGRAF" | "BOLD" | "ITALICS" | 
                    "LIST" | "ITEM" | "NEWLINE" | "LINX" => Token::Keyword(normalized),
                    _ => Token::Text(ident),
                }
            }
            _ => {
                let text = self.read_until_annotation();
                if text.is_empty() && self.ch != '\0' {
                    let fallback = self.ch.to_string();
                    self.read_char();
                    Token::Text(fallback)
                } else {
                    Token::Text(text)
                }
            }
        }
    }
}

pub struct Parser {
    lexer: Lexer,
    current_token: Token,
    peek_token: Token,
    variables: HashMap<String, String>, // Store variable values
}

impl Parser {
    pub fn new(mut lexer: Lexer) -> Self {
        let current_token = lexer.next_token();
        let peek_token = lexer.next_token();
        Parser { 
            lexer, 
            current_token, 
            peek_token,
            variables: HashMap::new(),
        }
    }

    fn advance(&mut self) {
        self.current_token = std::mem::replace(&mut self.peek_token, self.lexer.next_token());
    }

    fn expect_annotation(&mut self, expected: &str) -> Result<(), String> {
        match &self.current_token {
            Token::Annotation(a) if a == expected => { self.advance(); Ok(()) }
            _ => Err(format!("Expected annotation {}, found {:?}", expected, self.current_token)),
        }
    }

    fn expect_keyword(&mut self, expected: &str) -> Result<(), String> {
        match &self.current_token {
            Token::Keyword(k) if k == expected => { self.advance(); Ok(()) }
            _ => Err(format!("Expected keyword {}, found {:?}", expected, self.current_token)),
        }
    }

    pub fn parse_lolcode(&mut self) -> Result<String, String> {
        let mut html = String::from("<!DOCTYPE html>\n<html>\n");
        self.expect_annotation("#HAI")?;
        self.parse_comments()?;

        // Optional Head
        if self.current_token == Token::Annotation("#MAEK".into()) && 
           self.peek_token == Token::Keyword("HEAD".into()) {
            html.push_str(&self.parse_head()?);
        }

        html.push_str("<body>\n");
        html.push_str(&self.parse_body()?);
        html.push_str("</body>\n</html>");

        self.expect_annotation("#KBYE")?;
        Ok(html)
    }

    fn parse_head(&mut self) -> Result<String, String> {
        self.expect_annotation("#MAEK")?;
        self.expect_keyword("HEAD")?;
        let title_html = self.parse_title()?;
        self.expect_annotation("#MKAY")?;
        Ok(format!("<head>\n  {}\n</head>\n", title_html))
    }

    fn parse_title(&mut self) -> Result<String, String> {
        self.expect_annotation("#GIMMEH")?;
        self.expect_keyword("TITLE")?;
        let mut content = String::new();
        while let Token::Text(t) = &self.current_token {
            content.push_str(t);
            content.push(' ');
            self.advance();
        }
        self.expect_annotation("#OIC")?;
        Ok(format!("<title>{}</title>", content.trim()))
    }

    fn parse_body(&mut self) -> Result<String, String> {
        let mut body_html = String::new();
        while self.current_token != Token::Annotation("#KBYE".into()) && self.current_token != Token::EOF {
            match &self.current_token {
                Token::Annotation(a) => match a.as_str() {
                    "#OBTW" => { self.parse_comments()?; },
                    "#IHAZ" => { self.parse_variable_define()?; },
                    "#LEMMESEE" => body_html.push_str(&self.parse_variable_use()?),
                    "#MAEK" => body_html.push_str(&self.parse_block_element()?),
                    "#GIMMEH" => {
                        if self.peek_token == Token::Keyword("NEWLINE".into()) {
                            body_html.push_str("<br>\n");
                            self.advance(); // #GIMMEH
                            self.advance(); // NEWLINE
                        } else {
                            body_html.push_str(&self.parse_inline_element()?);
                        }
                    }
                    _ => return Err(format!("Unexpected annotation in body: {}", a)),
                },
                Token::Text(t) => {
                    body_html.push_str(t);
                    self.advance();
                },
                _ => self.advance(),
            }
        }
        Ok(body_html)
    }

    fn parse_variable_define(&mut self) -> Result<(), String> {
        self.expect_annotation("#IHAZ")?;
        let var_name = match &self.current_token {
            Token::Text(name) if !name.contains(' ') => name.clone(),
            _ => return Err("Expected single-word variable name".into()),
        };
        self.advance();
        self.expect_annotation("#ITIZ")?;
        let mut val = String::new();
        while let Token::Text(t) = &self.current_token {
            val.push_str(t);
            val.push(' ');
            self.advance();
        }
        self.variables.insert(var_name, val.trim().to_string());
        self.expect_annotation("#MKAY")?;
        Ok(())
    }

    fn parse_variable_use(&mut self) -> Result<String, String> {
        self.expect_annotation("#LEMMESEE")?;
        let val = match &self.current_token {
            Token::Text(name) => {
              let v = match self.variables.get(name) {
    Some(val) => val.clone(),
    None => return Err(format!("Undefined variable: {}", name)),
};
        self.expect_annotation("#MKAY")?;
        Ok(val)
    }
        }
    }
 fn parse_block_element(&mut self) -> Result<String, String> {
    self.expect_annotation("#MAEK")?;

    let tag = match &self.current_token {
        Token::Keyword(k) if k == "PARAGRAF" => "p",
        Token::Keyword(k) if k == "LIST" => "ul",
        _ => return Err("Expected PARAGRAF or LIST".into()),
    };

    let is_list = tag == "ul";
    self.advance();

    let mut inner_html = String::new();

    while self.current_token != Token::Annotation("#MKAY".into())
        && self.current_token != Token::EOF
    {
        if is_list {
            if self.current_token == Token::Annotation("#GIMMEH".into())
                && self.peek_token == Token::Keyword("ITEM".into())
            {
                inner_html.push_str(&self.parse_list_item()?);
            } else {
                break;
            }
        } else {
            match &self.current_token {
                Token::Annotation(a) if a == "#GIMMEH" => {
                    if self.peek_token == Token::Keyword("NEWLINE".into()) {
                        inner_html.push_str("<br>\n");
                        self.advance(); // #GIMMEH
                        self.advance(); // NEWLINE
                    } else {
                        inner_html.push_str(&self.parse_inline_element()?);
                    }
                }
                Token::Annotation(a) if a == "#LEMMESEE" => {
                    inner_html.push_str(&self.parse_variable_use()?);
                }
                Token::Text(t) => {
                    inner_html.push_str(t);
                    self.advance();
                }
                Token::Annotation(_) => break,
                _ => self.advance(),
            }
        }
    }

    self.expect_annotation("#MKAY")?;
    Ok(format!("<{}>{}</{}>\n", tag, inner_html, tag))
}
    fn parse_list_item(&mut self) -> Result<String, String> {
        self.expect_annotation("#GIMMEH")?;
        self.expect_keyword("ITEM")?;
        let mut content = String::new();
        while self.current_token != Token::Annotation("#OIC".into()) && self.current_token != Token::EOF {
            match &self.current_token {
                Token::Annotation(a) if a == "#GIMMEH" => content.push_str(&self.parse_inline_element()?),
                Token::Annotation(a) if a == "#LEMMESEE" => content.push_str(&self.parse_variable_use()?),
                Token::Text(t) => { content.push_str(t); self.advance(); },
                _ => self.advance(),
            }
        }
        self.expect_annotation("#OIC")?;
        Ok(format!("  <li>{}</li>\n", content))
    }

 fn parse_inline_element(&mut self) -> Result<String, String> {
    self.expect_annotation("#GIMMEH")?;

    let kw = match &self.current_token {
        Token::Keyword(k) => k.clone(),
        _ => return Err("Expected BOLD, ITALICS, or LINX".into()),
    };
    self.advance();

    let mut content = String::new();
    while let Token::Text(t) = &self.current_token {
        content.push_str(t);
        content.push(' ');
        self.advance();
    }

    self.expect_annotation("#OIC")?;

    if kw == "LINX" {
        let url = content.trim();
        Ok(format!("<a href=\"{}\">{}</a>", url, url))
    } else if kw == "BOLD" {
        Ok(format!("<b>{}</b>", content.trim()))
    } else if kw == "ITALICS" {
        Ok(format!("<i>{}</i>", content.trim()))
    } else {
        Err("Unexpected inline keyword".into())
    }
}

    fn parse_comments(&mut self) -> Result<(), String> {
        while let Token::Annotation(a) = &self.current_token {
            if a == "#OBTW" {
                self.advance();
               let mut comment = String::new();

    while self.current_token != Token::Annotation("#TLDR".into()) && self.current_token != Token::EOF {
    if let Token::Text(t) = &self.current_token {
        comment.push_str(t);
        comment.push(' ');
    }
    self.advance();
}

println!("<!-- {} -->", comment.trim());
                self.expect_annotation("#TLDR")?;
            } else { break; }
        }
        Ok(())
    }
}