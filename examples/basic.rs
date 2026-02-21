use stock_rust::{StockApi, Stocks};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let stocks = Stocks::new()?;
    let one = stocks.netease.get_stock("SH510500").await?;
    println!("{:?}", one);

    let list = stocks
        .tencent
        .get_stocks(&vec!["SH510500".into(), "SZ000001".into()])
        .await?;
    println!("{}", serde_json::to_string_pretty(&list)?);

    Ok(())
}
