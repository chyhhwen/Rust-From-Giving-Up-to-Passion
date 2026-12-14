//! Day 7 題 2 參考解答
//!
//! 執行：cargo run --example q2

#![allow(dead_code)] // 收盤價這裡用不到

use laravel::ErrorContext;
use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use serde::Deserialize;

/// 證交所 CSV 的一列。數字先當文字讀，因為 csv 會把數字讀成浮點數，存不準價格。
#[derive(Deserialize)]
struct Quote {
    #[serde(rename = "日期")]
    date: String,
    #[serde(rename = "證券代號")]
    code: String,
    #[serde(rename = "證券名稱")]
    name: String,
    #[serde(rename = "成交股數")]
    volume: String,
    #[serde(rename = "開盤價")]
    open: String,
    #[serde(rename = "最高價")]
    high: String,
    #[serde(rename = "最低價")]
    low: String,
    #[serde(rename = "收盤價")]
    close: String,
    #[serde(rename = "漲跌價差")]
    change: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum StockKind {
    Common,
    Etf,
}

impl StockKind {
    /// 第 4 天的答案。不交易的代號回傳 `None`。
    fn from_code(code: &str) -> Option<Self> {
        let digits = code.trim_end_matches(['A', 'L', 'R', 'T', 'U']);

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

/// 一支股票一天的價格（第 5 天）。
#[derive(Debug)]
struct DailyPrice {
    open: Decimal,
    high: Decimal,
    low: Decimal,
    close: Decimal,
    change: Decimal,
    volume: i64,
}

/// 我們交易的一支股票，和它這天的價格。沒有成交的話 `price` 是 `None`。
struct Row {
    code: String,
    name: String,
    kind: StockKind,
    price: Option<DailyPrice>,
}

/// 第 6 天的答案，改成回傳 `laravel::Result`，讀不懂時說是哪段文字。
fn parse_date(text: &str) -> laravel::Result<Date> {
    let number: i32 = text.parse().with_context(|| format!("{text:?} 不是日期"))?;

    Ok(Date::new(
        i16::try_from(number / 10_000 + 1911)?,
        i8::try_from(number / 100 % 100)?,
        i8::try_from(number % 100)?,
    )?)
}

/// `data` 資料夾裡的練習檔，例如 `practice-1.csv`。
fn practice_file(name: &str) -> laravel::Result<String> {
    let path = format!("{}/../data/{name}", env!("CARGO_MANIFEST_DIR"));

    std::fs::read_to_string(&path).with_context(|| format!("讀不到 {path}"))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Side {
    Buy,
    Sell,
}

/// 一筆交易的金額、手續費和證交稅（第 3、4 天）。
struct Charges {
    amount: i64,
    fee: i64,
    tax: i64,
}

impl Charges {
    fn new(side: Side, kind: StockKind, price: &Decimal, quantity: i64) -> Self {
        let amount = (price * Decimal::from(quantity)).to_i64().expect("金額放得進 i64");
        let minimum_fee = if quantity < 1_000 { 1 } else { 20 };
        let tax_per_mille = match kind {
            StockKind::Common => 3,
            StockKind::Etf => 1,
        };

        Self {
            amount,
            fee: (amount * 1_425 / 1_000_000).max(minimum_fee),
            tax: match side {
                Side::Buy => 0,
                Side::Sell => amount * tax_per_mille / 1_000,
            },
        }
    }

    /// 買進要付的錢。
    fn cost(&self) -> i64 {
        self.amount + self.fee
    }

    /// 賣出拿到的錢。
    fn proceeds(&self) -> i64 {
        self.amount - self.fee - self.tax
    }
}

impl DailyPrice {
    fn is_locked_up(&self) -> bool {
        self.high == self.low && self.change > Decimal::from(0)
    }

    fn is_locked_down(&self) -> bool {
        self.high == self.low && self.change < Decimal::from(0)
    }
}

/// 一筆當日有效的限價委託。
struct Order {
    code: &'static str,
    side: Side,
    price: Decimal,
    quantity: i64,
    trade_date: Date,
}

impl Order {
    /// 第 5 天的答案。
    fn fill_price(&self, day: &DailyPrice) -> Option<Decimal> {
        if self.quantity > day.volume {
            return None;
        }

        match self.side {
            Side::Buy if day.is_locked_up() => None,
            Side::Buy if day.open <= self.price => Some(day.open.clone()),
            Side::Buy if day.low <= self.price => Some(self.price.clone()),
            Side::Sell if day.is_locked_down() => None,
            Side::Sell if day.open >= self.price => Some(day.open.clone()),
            Side::Sell if day.high >= self.price => Some(self.price.clone()),
            _ => None,
        }
    }
}

/// 第 1 天的答案：1234567 → 1,234,567。
fn format_twd(amount: i64) -> String {
    let digits = amount.unsigned_abs().to_string();
    let mut text = String::new();

    for (i, digit) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            text.push(',');
        }
        text.push(digit);
    }

    if amount < 0 { format!("-{text}") } else { text }
}

fn d(text: &str) -> Decimal {
    text.parse().unwrap()
}

fn day(text: &str) -> Date {
    text.parse().unwrap()
}

/// 讀一份 CSV，回傳日期和我們交易的股票（不交易的代號跳過）。
fn read(csv: &str) -> laravel::Result<(Date, Vec<Row>)> {
    let mut date = None;
    let mut rows = Vec::new();

    for quote in csv::Reader::from_reader(csv.as_bytes()).deserialize::<Quote>() {
        let quote = quote.context("股價檔的格式不對")?;

        if date.is_none() {
            date = Some(parse_date(&quote.date)?);
        }

        let Some(kind) = StockKind::from_code(&quote.code) else {
            continue;
        };

        let price = if quote.close.is_empty() {
            None
        } else {
            let parse = |text: &str| {
                text.parse::<Decimal>()
                    .with_context(|| format!("{} 的價格 {text:?} 不對", quote.code))
            };

            Some(DailyPrice {
                open: parse(&quote.open)?,
                high: parse(&quote.high)?,
                low: parse(&quote.low)?,
                close: parse(&quote.close)?,
                change: parse(&quote.change)?,
                volume: quote.volume.parse().context("成交股數不對")?,
            })
        };

        rows.push(Row { code: quote.code, name: quote.name, kind, price });
    }

    let Some(date) = date else {
        return Err(laravel::Error::msg("股價檔裡沒有任何一列"));
    };

    Ok((date, rows))
}

/// 用 `date` 這天的 `rows` 撮合交易日是這天的委託，印出結果，回傳撮合後的現金。
fn settle(date: Date, rows: &[Row], orders: &[Order], mut cash: i64) -> i64 {
    for order in orders.iter().filter(|order| order.trade_date == date) {
        let Some(row) = rows.iter().find(|row| row.code == order.code) else {
            println!("  找不到 {}，委託作廢", order.code);
            continue;
        };

        let action = match order.side {
            Side::Buy => "買",
            Side::Sell => "賣",
        };
        print!("  {action} {} 股 {} {}，限價 {} → ", order.quantity, row.code, row.name, order.price);

        let Some(day) = &row.price else {
            println!("今天沒有成交，委託作廢");
            continue;
        };

        let Some(price) = order.fill_price(day) else {
            println!("沒成交，委託作廢");
            continue;
        };

        let charges = Charges::new(order.side, row.kind, &price, order.quantity);

        match order.side {
            Side::Buy => {
                cash -= charges.cost();
                println!("成交在 {price}，付出 {}", format_twd(charges.cost()));
            }
            Side::Sell => {
                cash += charges.proceeds();
                println!("成交在 {price}，拿到 {}", format_twd(charges.proceeds()));
            }
        }
    }

    cash
}

fn main() -> laravel::Result<()> {
    let orders = [
        Order { code: "2302", side: Side::Buy, price: d("151"), quantity: 1_000, trade_date: day("2026-12-02") },
        Order { code: "2603", side: Side::Buy, price: d("56"), quantity: 1_000, trade_date: day("2026-12-02") },
        Order { code: "1216", side: Side::Buy, price: d("78"), quantity: 1_000, trade_date: day("2026-12-03") },
        Order { code: "0099", side: Side::Buy, price: d("62.7"), quantity: 500, trade_date: day("2026-12-03") },
        Order { code: "2302", side: Side::Sell, price: d("157"), quantity: 1_000, trade_date: day("2026-12-04") },
        Order { code: "0099", side: Side::Sell, price: d("62.8"), quantity: 500, trade_date: day("2026-12-07") },
    ];

    let starting_cash = 1_000_000;
    let mut cash = starting_cash;

    for number in 1..=5 {
        let (date, rows) = read(&practice_file(&format!("practice-{number}.csv"))?)?;
        println!("{date}（{:?}）", date.weekday());
        cash = settle(date, &rows, &orders, cash);
    }

    println!("一週後現金 {}，賺了 {}", format_twd(cash), format_twd(cash - starting_cash));

    Ok(())
}
