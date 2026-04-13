    pub struct Lexer {
        input: Vec<char>,     // Source text stored as characters
        position: usize,      // Current character index
        read_position: usize, // Next character to read (lookahead)
        ch: char,             // Current character being inspected
    }

    #[derive(Debug, PartialEq, Clone)]
    pub enum Token {
        Annotation(String), // e.g., "#HAI", "#OBTW"
        Keyword(String),    // e.g., "HEAD", "TITLE"
        Text(String),       // Plain text content
        Error(String),      // Lexical error messages
        EOF,                // End of File
    }


    impl Lexer {
        pub fn new(input: String) -> Self {
            let mut l = Lexer {
                // 1. Load input into Vec<char> for easy indexing
                input: input.chars().collect(),
                // 2. Set initial positions to 0
                position: 0,
                read_position: 0,
                ch: '\0',
            };

            // 3. Call read_char() once to load the first character into l.ch
            l.read_char(); 
            l
        }

        pub fn read_char(&mut self) {
            if self.read_position >= self.input.len() {
                self.ch = '\0'; // End of input
            } else {
                self.ch = self.input[self.read_position];
            }
            
            self.position = self.read_position;
            self.read_position += 1;
        }


    fn read_annotation(&mut self) -> Token {
        let start = self.position; 
        
        self.read_char(); // Consume #
        while self.ch.is_alphabetic() {
            self.read_char();
        }

        // Collect the lexeme
        let lexeme: String = self.input[start..self.position].iter().collect();
        let normalized = lexeme.to_uppercase();

        // Validate against the legal set
        match normalized.as_str() {
            "#HAI" | "#KBYE" | "#OBTW" | "#TLDR" | "#MAEK" | 
            "#GIMMEH" | "#MKAY" | "#OIC" | "#IHAZ" | "#ITIZ" | "#LEMMESEE" => {
                Token::Annotation(normalized)
            }
            _ => {
                // If it's not in the list, it's a lexical error
                Token::Error(format!("Invalid annotation: {}", lexeme))
            }
        }
    }

    fn read_identifier(&mut self) -> String {
        let start = self.position;
        while self.ch.is_alphanumeric(){
            self.read_char();
        }
        // slice the input to get the identifier
        self.input[start..self.position].iter().collect()
    }
        fn skip_whitespace(&mut self) {
            // Only advance if the current character is a space, tab, or newline
            while self.ch == ' ' || self.ch == '\t' || self.ch == '\n' || self.ch == '\r' {
                self.read_char();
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

            _ => {
                let text = self.read_until_annotation();
                let trimmed = text.trim();

                if trimmed.is_empty() {
                    return self.next_token();
                }

                let normalized = trimmed.to_uppercase();

                match normalized.as_str() {
                    "HEAD" | "TITLE" | "PARAGRAF" | "BOLD" | "ITALICS" |
                    "LIST" | "ITEM" | "NEWLINE" | "LINX" => Token::Keyword(normalized),
                    _ => Token::Text(trimmed.to_string()),
                }
            }
        }
    }
    }        
    use std::env;
    use std::fs;

    fn main() {
        // Get filename from command line
        let args: Vec<String> = env::args().collect();

        if args.len() < 2 {
            println!("Usage: cargo run -- <input_file>");
            return;
        }

        let filename = &args[1];

        // Read file
        let input = fs::read_to_string(filename)
            .expect("Failed to read input file");

        // Create lexer
        let mut lexer = Lexer::new(input);

        // Loop through tokens
        loop {
            let tok = lexer.next_token();

            println!("{:?}", tok);

            // Stop on EOF or Error
            match tok {
                Token::EOF => break,
                Token::Error(_) => break,
                _ => {}
            }
        }
    }   
