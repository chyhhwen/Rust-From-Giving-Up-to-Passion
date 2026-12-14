use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model, update};
use laravel::time::Timestamp;

use crate::models::{Holding, Order, Side, Stock};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    /// 雜湊過的密碼。`serde(skip)` 讓它不會跑進模板或 JSON。
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    /// 現金，資料表的預設值是 1,000,000 元。
    #[default]
    pub cash: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub orders: HasMany<Order>,
    #[has_many]
    pub holdings: HasMany<Holding>,
    /// 自選股。中間的 stock_user 表一列就是「誰加了哪支股票」。
    #[belongs_to_many]
    pub watched_stocks: BelongsToMany<Stock>,
}

impl User {
    /// 現金加上 `amount`，負數就是扣掉。要在 [`User::lock`] 鎖住的 transaction 裡呼叫。
    pub async fn add_cash(&mut self, amount: i64) -> laravel::Result<()> {
        let user = self;

        update!(user { cash += amount }).await
    }

    /// 讀出使用者並鎖住這一列，直到 transaction 結束。會動到現金、委託或持股的地方都先拿這個鎖，
    /// 兩個同時進來的請求就不會花掉同一筆錢、賣掉同一批股票。
    pub async fn lock(id: i64) -> laravel::Result<User> {
        User::query()
            .filter(User::id.eq(id))
            .lock_for_update()
            .first_or_fail()
            .await
    }

    /// 持有的 `stock` 裡，還沒有被等待中的賣出委託占用的股數。
    pub async fn sellable(&self, stock: &Stock) -> laravel::Result<i64> {
        let held = self
            .holdings()
            .filter(Holding::stock_id.eq(stock.id))
            .value(Holding::quantity)
            .await?;

        let selling: Option<i64> = self
            .orders()
            .filter(Order::pending() & Order::stock_id.eq(stock.id) & Order::side.eq(Side::Sell))
            .sum(Order::quantity)
            .await?;

        Ok(held.unwrap_or(0) - selling.unwrap_or(0))
    }
}

/// 測試用的假會員：隨機的名字和電子郵件，密碼都是 password。（第 27 天）
#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            password: "password",
        })
    }
}
