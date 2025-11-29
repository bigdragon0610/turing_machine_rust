#[derive(Debug, PartialEq)]
enum State {
    Init,
    Add,
    End,
    Print,
}

#[derive(Debug)]
struct Machine {
    tape: Vec<char>,
    state: State,
    index: usize,
}

impl Machine {
    fn new(num: &str) -> Self {
        Self {
            tape: format!("BB{num}BB").chars().collect(),
            state: State::Init,
            index: 2,
        }
    }

    fn move_right(&mut self) {
        self.index += 1;
    }

    fn move_left(&mut self) {
        self.index -= 1;
    }

    fn write_char(&mut self, char: char) {
        self.tape[self.index] = char;
    }

    fn change_state(&mut self, state: State) {
        self.state = state;
    }

    fn run(&mut self) {
        let char = self.tape[self.index];
        match self.state {
            State::Init => {
                if char == 'B' {
                    self.move_left();
                    self.change_state(State::Add);
                } else {
                    self.move_right();
                }
            }
            State::Add => match char {
                '1' => {
                    self.write_char('0');
                    self.move_left();
                }
                '0' | 'B' | _ => {
                    self.write_char('1');
                    self.change_state(State::End);
                }
            },
            State::End => {
                if char == 'B' {
                    self.move_right();
                    self.change_state(State::Print);
                } else {
                    self.move_left();
                }
            }
            State::Print => {
                if char == 'B' {
                    return;
                } else {
                    print!("{}", char);
                    self.move_right();
                }
            }
        }
        self.run();
    }
}

fn main() {
    let mut machine = Machine::new("11111");
    machine.run();
}
