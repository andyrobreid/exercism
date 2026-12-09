#[derive(Debug, PartialEq, Eq)]
pub enum Comparison {
    Equal,
    Sublist,
    Superlist,
    Unequal,
}

pub fn sublist(first_list: &[i32], second_list: &[i32]) -> Comparison {
    if first_list == second_list {
        return Comparison::Equal;
    }

    if first_list.len() == second_list.len() {
        return Comparison::Unequal;
    }

    if first_list.is_empty() {
        return Comparison::Sublist;
    }

    if second_list.is_empty() {
        return Comparison::Superlist;
    }

    let mut flipped: bool = false;
    // determine large and small list
    let (large, small) = if first_list.len() >= second_list.len() {
        (first_list, second_list)
    } else {
        flipped = true;
        (second_list, first_list)
    };

    let n = (large.len() - small.len()) + 1;
    let l = small.len();

    // Scan slide the larger list return a
    for i in 0..n {
        let s = &large[i..i + l];
        if small == s {
            if flipped {
                return Comparison::Sublist;
            } else {
                return Comparison::Superlist;
            }
        }
    }

    Comparison::Unequal
}
