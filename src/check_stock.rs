use crate::models::ItemStockLow;
use crate::sap_client::SapServiceModel;
use reqwest::header::{HeaderMap, HeaderValue};
use serde_json::from_value;
use std::collections::HashMap;

pub async fn check_stock_low(warehouse: &str) ->Result<Vec<ItemStockLow>,Box<dyn std::error::Error>> {

    let mut headers = HeaderMap::new();
    headers.insert("Prefer", HeaderValue::from_static("odata.maxpagesize=300"));

    let sap  = SapServiceModel::new(Some(headers))?;

    // Url para la consulta de la busqueda
    let url = "/view.svc/B1_AlertStockLowB1SLQuery";

    let mut total_items = Vec::<ItemStockLow>::new();
    // PAra que la paginacion funcione
    let skip = 0;
    let top = 300;

    // Para almacenar la query
    let mut query = HashMap::new();


    // Filtro para la busqueda por almacen
    let almacen_filter = format!("Almacen eq '{}'", warehouse);
    query.insert("$filter".to_string(),almacen_filter);
    query.insert("$top".to_string(), top.to_string());
    query.insert("$skip".to_string(), skip.to_string());


    // Hacer la consulta
    let mut res = sap.get_data(url, Some(&query)).await?;

    loop {
        if let Some(item_json) = res.get("value") {
            let batch:Vec<ItemStockLow> = from_value(item_json.clone())?;
            total_items.extend(batch);
        }


        if let Some(next_url) = res.get("@odata.nextLink").and_then(|v| v.as_str()){
            println!("SAP limitó la página. Pidiendo siguientes registros en Almacen :{} ...  (Total actual: {})",warehouse, total_items.len());
            res = sap.get_data(next_url, None).await?;
        }else{
            break;
        }
    }
    println!("✅ Proceso completado. Total recuperado: {} en Almacen : {}", total_items.len(), warehouse);
    Ok(total_items)
}