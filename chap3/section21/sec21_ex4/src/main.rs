use std::collections::HashMap;

#[derive(Debug)]
struct Student {
    name: String,
    score: u32,
}

#[derive(Debug)]
enum ParseError {
    Format,
    Score,
}

fn parse_line(line: &str) -> Result<(String, Student), ParseError> {
    let mut parts = line.split(',');

    let id = match parts.next() {
        Some(value) => value.trim(),
        None => return Err(ParseError::Format),
    };
    let name = match parts.next() {
        Some(value) => value.trim(),
        None => return Err(ParseError::Format),
    };
    let score_text = match parts.next() {
        Some(value) => value.trim(),
        None => return Err(ParseError::Format),
    };

    if id.is_empty() || name.is_empty() || parts.next().is_some() {
        return Err(ParseError::Format);
    }

    let score: u32 = match score_text.parse() {
        Ok(value) => value,
        Err(_) => return Err(ParseError::Score),
    };

    Ok((
        id.to_string(),
        Student {
            name: name.to_string(),
            score,
        },
    ))
}

fn main() {
    let lines = vec![
        "s001,Alice,80",
        "s002,Bob,70",
        "s001,Alice,95",
        "BadLine",
        "s003,Carol,abc",
        "s001,Charlie,65",
    ];

    let mut students: HashMap<String, Student> = HashMap::new();

    for line in &lines {
        match parse_line(line) {
            Ok((id, student)) => {
                if students.contains_key(&id) {
                    println!("skip ({}): 登録済みのIDです", line);
                } else {
                    students.insert(id, student);
                }
            }
            Err(e) => println!("skip ({}): {:?}", line, e),
        }
    }

    println!("登録件数: {}", students.len());

    for (id, student) in &students {
        println!(
            "{}: {} ({}点)",
            id,
            student.name,
            student.score
        );
    }

    if let Some(student) = students.get("s002") {
        println!(
            "検索結果: {} ({}点)",
            student.name,
            student.score
        );
    }
}