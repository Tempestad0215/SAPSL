use reqwest::Client;
use serde::{Deserialize, Serialize};

// Estructura para la respuesta del Login
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct SapSessionModel {
    #[serde(rename = "@odata.context")]
    pub odata_context: String,
    pub session_id: String,
    pub session_timeout: i32,
    pub version: String,
}



#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ItemStockLow {
    #[serde(rename = "Codigo")]
    pub codigo: String,
    #[serde(rename = "Descripcion")]
    pub descripcion: Option<String> ,
    #[serde(rename = "Id_Adicional")]
    pub id_adicional: Option<String>,
    pub disponible: Option<f32>,
    pub compra_minima: Option<f32>,
    pub stock_minimo: Option<f32>,
    pub stock_maximo: Option<f32>,
    pub almacen: String,
    pub cantidad_ultima_compra: Option<f32>,
    pub costo_ultima_compra: Option<f32>,
    pub fecha_ultima_compra: Option<String>,
    #[serde(rename ="id__")]
    pub id_interno: Option<f32>,

}


pub struct SapServiceModel {
    pub client: Client,
    pub base_url: String
}