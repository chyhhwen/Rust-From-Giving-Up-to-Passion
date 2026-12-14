//! Day 2 題 2 參考解答
//!
//! 執行：cargo run --example q2

use laravel::numeric::Decimal;

fn tick(price: &Decimal) -> Decimal {
    let cents = match price.to_i64().unwrap_or(i64::MAX) {
        ..10 => 1,
        ..50 => 5,
        ..100 => 10,
        ..500 => 50,
        ..1_000 => 100,
        _ => 500,
    };

    Decimal::from(cents) / Decimal::from(100)
}

fn check_price(price: &Decimal) -> Result<(), String> {
    if *price <= Decimal::from(0) {
        return Err("價格要大於 0。".to_owned());
    }

    // 先擋掉三位小數：不然 9.999 會被當成「不是 0.01 的倍數」，訊息不夠清楚。
    if price.normalized().fractional_digit_count() > 2 {
        return Err("價格最多兩位小數。".to_owned());
    }

    let tick = tick(price);

    if !(price / &tick).is_integer() {
        return Err(format!("這個價位的價格要是 {tick} 元的倍數。"));
    }

    Ok(())
}

fn main() {
    for text in ["152.5", "152.3", "152.50", "0", "-5", "9.999", "49.95", "49.97", "1005", "1003"] {
        let price: Decimal = text.parse().unwrap();
        println!("{text:>7} → {:?}", check_price(&price));
    }
}
