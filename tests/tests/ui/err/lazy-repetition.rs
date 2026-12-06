use logos::Logos;

#[derive(Logos)]
enum LazyToken {
    #[regex(r"/\*.*?\*/")]
    Comment,
}

#[derive(Logos)]
#[logos(skip r"[ \t\n]+?")]
pub enum LazySkip {
    #[token("bar")]
    Bar,
}

#[derive(Logos)]
enum LazyOptional {
    #[regex(r"ab??")]
    A,
}

#[derive(Logos)]
enum LazyBounded {
    #[regex(r"ab{1,3}?")]
    A,
}

fn main() {}
