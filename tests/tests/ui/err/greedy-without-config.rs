use logos::Logos;

// All of these should fail to compile since they are missing the
// allow_greedy = true flag.

#[derive(Logos)]
enum GreedyToken {
    #[regex("(a|b.*)")]
    Dotall,
}

#[derive(Logos)]
#[logos(skip r".+")]
pub enum GreedySkip {
    #[token("bar")]
    Bar,
}

// A greedy dot repetition nested inside another repetition is still a
// greedy dot repetition, even though the outer repetition is not itself
// a dot repetition.
#[derive(Logos)]
enum NestedGreedyToken {
    #[regex(r"(a.*)+")]
    Dotall,
}

#[derive(Logos)]
enum NestedGreedyBoundedToken {
    #[regex(r"(x.+y){2}")]
    Dotall,
}

#[derive(Logos)]
#[logos(skip r"(.+)+")]
pub enum NestedGreedySkip {
    #[token("bar")]
    Bar,
}

fn main() {}
