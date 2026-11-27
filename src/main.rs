use zbus::{Result};
use ledcontrol::LedController;


#[tokio::main]
async fn main() -> Result<()> {
    let led_contrller = LedController::new().await?;
    let mut result = led_contrller.change_rbg(255, 255, 0).await;
    println!("{:?}",result);
    result = led_contrller.change_mode(0).await;
    println!("{:?}",result);
    return Ok(());
}
