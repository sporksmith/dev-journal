fn main() {
    let mut buf = [0u8; 1000];
    aws_lc_rs::rand::fill(&mut buf).unwrap();
}
