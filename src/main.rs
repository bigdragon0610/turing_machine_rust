fn main() {
    let mut tape: Vec<char> = "BB11119BB".chars().collect();
    let mut state = State::Init;
    let mut index = 2; // 恣意的な値！

    loop {
        match state {
            State::Init => {
                if tape[index] == 'B' {
                    index -= 1;
                    state = State::Add;
                } else {
                    index += 1;
                }
            }
            State::Add => match tape[index] {
                '0' => {
                    tape[index] = '1';
                    state = State::End;
                }
                '1' => {
                    tape[index] = '0';
                    index -= 1;
                }
                'B' | _ => {
                    tape[index] = '1';
                    state = State::End;
                }
            },
            State::End => {
                if tape[index] == 'B' {
                    index += 1;
                    state = State::Print;
                } else {
                    index -= 1;
                }
            }
            State::Print => {
                if tape[index] == 'B' {
                    break;
                } else {
                    print!("{}", tape[index]);
                    index += 1;
                }
            }
        }
    }
}

#[derive(PartialEq)]
enum State {
    Init,
    Add,
    End,
    Print,
}
