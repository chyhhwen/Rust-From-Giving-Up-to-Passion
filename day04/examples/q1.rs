//! Day 4 題 1 參考解答
//!
//! 執行：cargo run --example q1

#[derive(Clone, Copy, Debug, PartialEq)]
enum StockKind {
    Common,
    Etf,
}

impl StockKind {
    fn from_code(code: &str) -> Option<Self> {
        // 槓桿（L）、反向（R）這些 ETF 的代號後面有一個英文字母，先去掉再看數字。
        let digits = code.trim_end_matches(['A', 'L', 'R', 'T', 'U']);

        // 去掉之後還有不是數字的字（像 2881A 的特別股、00710B 的債券 ETF），就不是這裡交易的東西。
        // 空字串的 all() 是 true，下面的規則會再擋掉它。
        if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }

        if digits.starts_with("00") {
            return Some(Self::Etf);
        }

        let is_common = code.len() == 4 && code == digits && !code.starts_with('0') && !code.starts_with("91");

        is_common.then_some(Self::Common)
    }
}

fn main() {
    for code in [
        "2301", "1216", "8996", "0050", "0099", "006208", "00632R", "00635U", "00400A", "9105", "910322", "2881A",
        "00710B", "01001T", "020011", "",
    ] {
        println!("{code:>7} → {:?}", StockKind::from_code(code));
    }
}
