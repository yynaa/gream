pub type Record {
  Record(name: String, count: Int)
}

pub type Choice(a) {
  Nothing
  One(a)
  Mixed(a, a, label: String)
}

pub type Tree(a) {
  Leaf(a)
  Branch(List(Tree(a)))
}

pub type EmptyRecord {
  EmptyRecord
}

pub type Wrapper(a) {
  Wrapper(value: a)
}

pub type RustNames {
  RustNames(self: Int, match: String, ctx: String, value: Int)
}

pub type Large {
  Large(Int, Int, Int, Int, Int, Int, Int, Int, Int, Int)
}

pub fn zero() -> Int { 7 }

pub fn identity(value: a) -> a { value }

pub fn pair(first: Int, second: Int) -> #(Int, Int) { #(first, second) }
