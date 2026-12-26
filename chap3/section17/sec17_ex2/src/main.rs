enum Op {
    Add(i32, i32),
    Sub(i32, i32),
    Div(i32, i32),
}

fn evaluate(op: &Op) {
    match op {
        Op::Add(a, b) => {
            println!("{} + {} = {}", a, b, a + b);
        }
        Op::Sub(a, b) => {
            println!("{} - {} = {}", a, b, a - b);
        }
        Op::Div(a, b) => {
            if *b == 0 {
                println!("{} / {} -> エラー: 0で割ることはできません", a, b);
            } else {
                println!("{} / {} = {}", a, b, a / b);
            }
        }
    }
}

fn main() {
    let op1 = Op::Add(10, 5);
    let op2 = Op::Sub(10, 5);
    let op3 = Op::Div(10, 3);
    let op4 = Op::Div(10, 0);
    evaluate(&op1);
    evaluate(&op2);
    evaluate(&op3);
    evaluate(&op4);
}