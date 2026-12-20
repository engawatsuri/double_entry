use object::write::{
    Object,
    Symbol,
    SymbolSection
};
use object::{
    Architecture,
    BinaryFormat,
    Endianness,
    SectionKind,
    SymbolFlags,
    SymbolKind,
    SymbolScope,
};
use std::*;

enum CharType {
    Whitespace,
    SingleSymbol,
    ComplexSymbol,
    Other,
}

impl CharType {
    pub fn from_char(c: char) -> Self {
        match c {
            '\s' | '\t' | '\n' => Self::Whitespace,
            '=' | ':' | '(' | ')' | '[' | ']' | '{' | '}' => Self::SingleSymbol,
            '!'..='/' | ':'..='@' | '['..='`' | '{'..='~' => Self::ComplexSymbol,
            _ => Self::Other,
        }
    }
}

#[derive(Debug)]
struct Line {
    item: String,
    memory: String,
}

#[derive(Debug)]
struct Transaction {
    debtor: Vec<Line>,
    creditor: Vec<Line>,
    function: String,
}

#[derive(Debug)]
struct Bookkeeping {
    transaction: Vec<Transaction>,
}

impl Bookkeeping {
    pub fn from_token(token: &Vec<String>) -> Self {
        let mut sentences = Vec::new();
        let mut sentence = Vec::new();
        for dt in token {
            if dt != ";" {
                sentence.push(dt);
            } else {
                sentences.push(sentence);
                sentence = Vec::new();
            }
        }
        let mut transaction = Vec::new();
        for ds in sentences {
            let mut debtor = Vec::new();
            let mut creditor = Vec::new();
            let mut function = String::new();
            let mut is_debtor = true;
            for dt in ds.chunks(3) {
                if dt.len() != 3 { todo!() }
                if dt[1] == ':' {
                    if is_debtor {
                        debtor.push(Line {
                            item: dt[0],
                            memory: dt[2],
                        });
                    } else {
                        creditor.push(Line {
                            item: dt[0],
                            memory: dt[2],
                        });
                    }
                } else if dt[0] == '=' || dt[2] == '=' {
                    function = dt[1];
                }
            }
            transaction.push(Transaction {
                debtor: debtor,
                creditor: creditor,
                function: function,
            });
        }
        Self {
            transaction: transaction,
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = env::args().collect();
    let source = fs::read_to_string(args[1])?;
    let mut token = Vec::new();
    let mut dt = String::new();
    let mut char_type = CharType::Whitespace;
    for sc in source.chars() {
        let new_char_type = CharType::from_char(sc);
        if new_char_type == char_type {
            dt.push(sc);
        } else {
            if char_type != CharType::Whitespace {
                token.push(dt);
            }
            dt = String::new();
            char_type = new_char_type;
        }
    }
    let bookkeeping = dbg!(Bookkeeping::from_token(&token));

    let mut obj = Object::new(
        BinaryFormat::Elf,
        Architecture::X86_64,
        Endianness::Little,
    );

    // Text code:
    // exit(42)
    let code: Vec<u8> = vec![
        0xb8, 0x3c, 0x00, 0x00, 0x00, // mov eax, 60
        0xbf, 0x2a, 0x00, 0x00, 0x00, // mov edi, 42
        0x0f, 0x05,                   // syscall
    ];
    obj.append_section_data(obj.add_section(
        Vec::new(),
        b".text".to_vec(),
        SectionKind::Text,
    ), &code, 1);
    obj.add_symbol(Symbol {
        name: b"_start".to_vec(),
        value: 0,
        size: code.len() as u64,
        kind: SymbolKind::Text,
        scope: SymbolScope::Linkage,
        weak: false,
        section: SymbolSection::Section(text),
        flags: SymbolFlags::None,
    });

    fs::write("a.o", obj.write()?)?;

    Ok(())
}
