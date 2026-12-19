use qrcode::{render::unicode, QrCode};
use whatsapp_rust::prelude::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bot = Bot::builder()
        .with_backend(SqliteStore::open("whatsapp.db").await?)
        .on_qr_code(|code, _timeout| async move {
            let art = QrCode::new(code.as_bytes())
                .expect("qr")
                .render::<unicode::Dense1x2>()
                .build();
            println!("QR:\n{art}");
        })
        .on_message(|ctx| async move {
            if ctx.message.text_content() == Some("ping") {
                let _ = ctx.reply("pong").await;
            }
        })
        .build()
        .await?;
    println!("bot arrancado, esperando vinculacion");
    bot.run().await;
    Ok(())
}
