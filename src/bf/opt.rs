use std::collections::HashMap;

use tracing::*;

use super::Op;

pub fn match_algorithm(algorithm: &str, code: &str) -> Option<HashMap<char, i32>> {
    // Whenever we encounter an identifier thats not a brainfuck command, we
    // will match it to a location in the code.
    let mut matches = HashMap::new();
    let mut current_index = 0;

    // Assume the identifiers are single characters
    let mut i_algo = 0;
    let mut i_code = 0;
    while i_algo < algorithm.len() && i_code < code.len() {
        let algo_char = algorithm.chars().nth(i_algo).unwrap();
        let code_char = code.chars().nth(i_code).unwrap();
        if algo_char.is_whitespace() {
            // If the algorithm character is whitespace, we skip it
            i_algo += 1;
            continue;
        }
        if code_char.is_whitespace() {
            // If the code character is whitespace, we skip it
            i_code += 1;
            continue;
        }

        if algo_char == code_char {
            info!("Matched character: {}", algo_char);
            // If the characters match, we move to the next character in both strings
            i_algo += 1;
            i_code += 1;
        } else if !algo_char.is_ascii_punctuation() {
            i_algo += 1;
            info!("Found identifier: {}", algo_char);
            if algo_char.is_uppercase() {
                // Get a value
                let mut value = 0;
                while let Some(ch) = code.chars().nth(i_code) {
                    if ch == '+' {
                        value += 1;
                    } else if ch == '<' {
                        value -= 1;
                    } else {
                        break;
                    }
                    i_code += 1;
                }

                if let Some(existing_value) = matches.get(&algo_char) {
                    if *existing_value != value {
                        error!("Identifier '{}' already matched with value {}, but found with value {}", algo_char, existing_value, value);
                        return None; // If the identifier is already matched to a different value, we can't match the algorithm
                    }
                    info!(
                        "Identifier '{}' already matched with value {}",
                        algo_char, value
                    );
                } else {
                    matches.insert(algo_char, value);
                    info!("Matched identifier: {} with value {}", algo_char, value);
                }
            } else {
                // Go through the code and count up the `>` or `<` characters
                while let Some(ch) = code.chars().nth(i_code) {
                    if ch == '>' {
                        current_index += 1;
                    } else if ch == '<' {
                        current_index -= 1;
                    } else {
                        break;
                    }
                    i_code += 1;
                }

                // Move through the algorithm and subtract any following movements
                while i_algo < algorithm.len() {
                    let next_char = algorithm.chars().nth(i_algo).unwrap();
                    if next_char == '>' {
                        current_index -= 1;
                    } else if next_char == '<' {
                        current_index += 1;
                    } else {
                        break; // Stop when we hit a non-movement character
                    }
                    i_algo += 1;
                }

                if let Some(existing_index) = matches.get(&algo_char) {
                    if *existing_index != current_index {
                        error!(
                            "Identifier '{}' already matched at index {}, but found at index {}",
                            algo_char, existing_index, current_index
                        );
                        return None; // If the identifier is already matched to a different index, we can't match the algorithm
                    }
                    info!(
                        "Identifier '{}' already matched at index {}",
                        algo_char, current_index
                    );
                } else {
                    matches.insert(algo_char, current_index);
                    info!(
                        "Matched identifier: {} at index {}",
                        algo_char, current_index
                    );
                }
            }
        } else if code_char == '>' || code_char == '<' {
            current_index += if code_char == '>' { 1 } else { -1 };
            i_code += 1;
        } else {
            error!("Algorithm character '{}' does not match code character '{}' at code index {i_code} and algorithm index {i_algo}", algo_char, code_char);
            return None; // If the characters don't match, we can't match the algorithm
        }
    }

    Some(matches)
}

#[cfg(test)]
mod tests {
    use crate::{init_logging, StaticLocation, Table};

    use super::*;

    #[test]
    fn test_match_algorithm() {
        let algorithm = "x[-]";
        let code = ">>>><<<[-]>>><";
        let result = match_algorithm(algorithm, code);
        assert!(result.is_some());

        let matches = result.unwrap();
        assert_eq!(matches.get(&'x'), Some(&1));
    }

    #[test]
    fn test_assign() {
        init_logging();
        // temp0.zero()
        //     + &x.set_from(lhs)
        //     + &while_on(&y, x.inc() + &temp0.inc() + &y.dec())
        //     + &while_on(&temp0, y.inc() + &temp0.dec())
        //     + &dest.set_from(x)

        // temp0[-]
        // x[-]
        // y[x+temp0+y-]
        // temp0[y+temp0-]

        // temp0.zero()
        //     + &x.zero()
        //     + &while_on(&y, x.inc() + &temp0.inc() + &y.dec())
        //     + &while_on(&temp0, y.inc() + &temp0.dec())
        let algo = r#"0[-]
x[-]
y[x+0+y-]
0[y+0-]"#;
        let code = StaticLocation::Address(2).set_from(StaticLocation::Address(3));
        info!("Code: {}", code);
        // let code = StaticLocation::plus(StaticLocation::Address(5), StaticLocation::Address(6), StaticLocation::Address(7));
        let result = match_algorithm(algo, &code.to_string());
        assert!(result.is_some());
        let matches = result.unwrap();
        info!("Matches: {:?}", matches);
    }

    #[test]
    fn test_index_algorithm() {
        crate::init_logging();
        let algo = r#"0[-]1[-]2[-]y[1+2+y-]2[y+2-]
        z[0+2+z-]2[z+2-]
        x>>[[>>]+[<<]>>-]+
        [>>]<[-]<[<<]
        >[>[>>]<+<[<<]>-]
        >[>>]<<[-<<]"#;

        let table = Table::new(100, crate::StaticLocation::Address(10));
        let code = table.set(
            crate::StaticLocation::Address(2),
            crate::StaticLocation::Address(3),
        );
        info!("Code: {}", code);
        info!("Algorithm: {}", algo);
        let result = match_algorithm(algo, &code);
        assert!(result.is_some());

        info!("Matches: {:?}", result.unwrap());
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PatternOp {
    BasicOp(Op),
    VariableLocation(char),
    VariableAdd(char),
}


#[derive(Debug, Clone, PartialEq)]
pub struct Matcher {
    pattern: Vec<PatternOp>,
    curr_pattern_idx: usize,
    curr_tape_idx: i64,
    matches: HashMap<char, i32>,
}

impl Matcher {
    pub fn new(pattern: &[PatternOp]) -> Self {
        Matcher { pattern: pattern.to_vec(), curr_pattern_idx: 0, curr_tape_idx: 0, matches: HashMap::new() }
    }

    pub fn get_current_pattern_op(&self) -> Option<&PatternOp> {
        self.pattern.get(self.curr_pattern_idx)
    }

    pub fn get_var(&self, var: char) -> Option<i32> {
        self.matches.get(&var).copied()
    }

    pub fn set_var(&mut self, var: char, value: i32) {
        self.matches.insert(var, value);
    }

    pub fn reset(&mut self) {
        self.curr_pattern_idx = 0;
        self.curr_tape_idx = 0;
        self.matches.clear();
    }

    pub fn match_op(&mut self, op: &super::Op) -> bool {
        use PatternOp::*;

        match (self.get_current_pattern_op().copied(), op) {
            (Some(VariableAdd(x)), Op::Add(y)) => {
                let var_value = self.get_var(x);
                if var_value == Some(*y) {
                    self.curr_pattern_idx += 1;
                    true
                } else if var_value.is_none() {
                    self.set_var(x, *y);
                    self.curr_pattern_idx += 1;
                    true
                } else {
                    error!("Variable {} expected to be {}, but found {}", x, y, var_value.unwrap());
                    false
                }
            }
            (Some(VariableAdd(x)), _) => {
                if let Some(var_value) = self.get_var(x) {
                    if var_value == 0 {
                        self.curr_pattern_idx += 1;
                        self.match_op(op)
                    } else {
                        error!("Variable {} expected to be 0, but found {}", x, var_value);
                        false
                    }
                } else {
                    self.set_var(x, 0);
                    self.curr_pattern_idx += 1;
                    self.match_op(op)
                }
            }

            (Some(VariableLocation(x)), Op::Move(y)) => {
                self.curr_tape_idx += *y as i64;
                if let Some(var_value) = self.get_var(x) {
                    if var_value == self.curr_tape_idx as i32 {
                        self.curr_pattern_idx += 1;
                        true
                    } else {
                        error!("Variable {} expected at index {}, but found at {}", x, var_value, self.curr_tape_idx);
                        false
                    }
                } else {
                    self.set_var(x, self.curr_tape_idx as i32);
                    self.curr_pattern_idx += 1;
                    true
                }
            }
            (Some(VariableLocation(x)), _) => {
                if let Some(var_value) = self.get_var(x) {
                    if var_value == self.curr_tape_idx as i32 {
                        self.curr_pattern_idx += 1;
                        self.match_op(op)
                    } else {
                        error!("Variable {} expected at index {}, but found at {}", x, var_value, self.curr_tape_idx);
                        false
                    }
                } else {
                    self.set_var(x, self.curr_tape_idx as i32);
                    self.curr_pattern_idx += 1;
                    self.match_op(op)
                }
            }

            (Some(BasicOp(pattern_op)), op) => {
                if pattern_op == *op {
                    self.curr_pattern_idx += 1;
                    true
                } else {
                    error!("Pattern operation {:?} does not match operation {:?}", pattern_op, op);
                    false
                }
            }

            _ => false,
        }
    }

    pub fn match_algo(&self, algo: &[Op]) -> Option<HashMap<char, i32>> {
        let mut matcher = self.clone();
        for op in algo {
            if !matcher.match_op(op) {
                return None;
            }
        }
        Some(matcher.matches)
    }
}

pub fn parse_pattern(pattern: &str) -> Vec<PatternOp> {
    let mut ops = Vec::new();
    let mut chars = pattern.chars().peekable();
    use PatternOp::*;

    while let Some(ch) = chars.next() {
        if ch.is_whitespace() {
            continue;
        }
        if ch.is_ascii_uppercase() {
            // Variable location
            ops.push(VariableLocation(ch));
        } else if ch.is_ascii_lowercase() {
            // Variable add
            ops.push(VariableAdd(ch));
        } else {
            // Regular operation
            ops.push(BasicOp(Op::from(ch)));
        }
    }

    // Find all `[` `-` `]` patterns and convert them to Zero operations
    let mut i = 0;
    while i < ops.len() {
        if let Some(BasicOp(Op::While)) = ops.get(i) {
            // Check for the pattern [x+0+y-]
            if i + 2 < ops.len() && matches!(ops[i + 1],
                BasicOp(Op::Add(_)) | VariableAdd(_) | VariableLocation(_)
            ) && matches!(ops[i + 2], BasicOp(Op::End)) {
                // Replace the pattern with a Zero operation
                ops[i] = BasicOp(Op::Zero);
                ops.remove(i + 1); // Remove the Add operation
                ops.remove(i + 1); // Remove the End operation
            } else {
                // If the pattern does not match, we just keep the While operation
                i += 1;
            }
        } else {
            // If it's not a While operation, we just keep it as is
            i += 1;
        }
    }

    ops
}


#[cfg(test)]
mod matcher_tests {
    use super::*;
    use crate::bf::{parse, Op};
    use crate::bf::opt::PatternOp;
    use crate::init_logging;

    #[test]
    fn test_matcher() {
        init_logging();
        use PatternOp::*;
        let pattern = parse_pattern("T[-]X[-]Y[X+T+Y-]T[Y+T-]");
        let matcher = Matcher::new(&pattern);

        let algo = crate::bf::parse::parse("[-]>[-]>[<+<+>>-]<<[>>+<<-]").unwrap();

        println!("Algo: {:?}", algo);
        println!("Matcher: {:?}", matcher);
        println!("Match result: {:#?}", matcher.match_algo(&algo));
    }

    #[test]
    fn test_matcher_add() {
        init_logging();
        use PatternOp::*;
        let pattern1 = parse_pattern("T[-]Y[X+T+Y-]T[Y+T-]");
        let matcher1 = Matcher::new(&pattern1);

        let algo = crate::bf::parse::parse("[-]>>[<+<+>>-]<<[>>+<<-]").unwrap();

        println!("Algo: {:?}", algo);
        println!("Matcher1: {:?}", matcher1);
        println!("Match result1: {:#?}", matcher1.match_algo(&algo));
        println!("Matcher2: {:?}", matcher2);
        println!("Match result2: {:#?}", matcher2.match_algo(&algo));
    }
}