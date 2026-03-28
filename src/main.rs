mod models;
mod sap_client;
mod check_stock;
mod new_excel;
mod resend;

use crate::check_stock::check_stock_low;
use crate::new_excel::create_excel;
use crate::resend::send_email;

#[tokio::main]
async fn main()->Result<(),Box<dyn std::error::Error>> {
    let info_alm1 = check_stock_low("ALM1").await?;
    let info_alm2 = check_stock_low("ALM2").await?;
    //
    create_excel(&info_alm1,"ALM1").await?;
    create_excel(&info_alm2,"ALM2").await?;

    send_email("ALM1", &info_alm1.len()).await?;
    send_email("ALM2", &info_alm2.len()).await?;

    Ok(())
}

