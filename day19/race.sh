#!/usr/bin/env bash
# 第 19 天題 2 用：登入以後，同時送出兩筆一樣的委託，看看兩筆是不是都成功了。
# 用法：bash race.sh 電子郵件 密碼 股票代號 限價 股數
# 例如：bash race.sh ming@example.com password123 6201 8.02 1000
# 要先在另一個終端機跑 cargo run --bin q2（或 cargo run --example q2）。Windows 請用 Git Bash。
set -euo pipefail

email=$1; password=$2; code=$3; price=$4; quantity=$5
base=http://127.0.0.1:8000
jar=$(mktemp)
trap 'rm -f "$jar"' EXIT

token() { curl -s -c "$jar" -b "$jar" "$base$1" | grep -o 'name="_token" value="[^"]*"' | head -1 | sed 's/.*value="//; s/"$//'; }
cash() { curl -s -b "$jar" "$base/account" | grep -o '[0-9,-]* 元' | head -1; }

# 登入。電子郵件和密碼放在 POST 的內容裡，不放在網址。
curl -s -c "$jar" -b "$jar" -e "$base/login" -o /dev/null \
    --data-urlencode "_token=$(token /login)" --data-urlencode "email=$email" --data-urlencode "password=$password" \
    "$base/login"

page=$(curl -s -c "$jar" -b "$jar" "$base/stocks/$code")
stock_id=$(echo "$page" | grep -o 'name="stock_id" value="[0-9]*"' | head -1 | grep -o '[0-9]*"' | tr -d '"')
csrf=$(echo "$page" | grep -o 'name="_token" value="[^"]*"' | head -1 | sed 's/.*value="//; s/"$//')

echo "送出前：現金 $(cash)"

for i in 1 2; do
    curl -s -b "$jar" -e "$base/stocks/$code" -o /dev/null \
        --data "_token=$csrf&stock_id=$stock_id&side=buy&price=$price&quantity=$quantity" "$base/orders" &
done
wait

echo "送出後：現金 $(cash)"
