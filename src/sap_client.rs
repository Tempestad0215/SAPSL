pub(crate) use crate::models::{SapServiceModel, SapSessionModel};
use reqwest::header::HeaderMap;
use reqwest::{Client, Response};
use serde_json::Value;
use std::collections::HashMap;


const SAP_BASE_URL:&str = "https://10.17.1.23:50000/b1s/v2/";

impl SapServiceModel {

    // Crear la instancia del client
    pub fn new (custom_header: Option<HeaderMap>)-> Result<Self, Box<dyn std::error::Error>> {
        let mut headers = HeaderMap::new();
        headers.insert("Content-Type", "application/json".parse()?);

        if let Some(h) = custom_header {
            for (key, value ) in h.iter(){
                headers.insert(key.clone(), value.clone());
            }
        }

        let client = Client::builder()
            .danger_accept_invalid_certs(true)
            .cookie_store(true)
            .default_headers(headers)
            .build()?;

        Ok(Self {
            client,
            base_url: SAP_BASE_URL.to_string()
        })
    }

    // Hacer login en la base de datos
    async fn login(&self) ->Result<SapSessionModel, Box<dyn std::error::Error>> {
        let url = format!("{}/Login", self.base_url);

        const SAP_DB:&str = "SBO10_DEPO_FERRETERO";
        const SAP_USER:&str = "manager";
        const SAP_PASSWORD:&str = "105020947";

        let mut body = HashMap::new();
        body.insert("UserName".to_string(), SAP_USER.to_string());
        body.insert("Password".to_string(), SAP_PASSWORD.to_string());
        body.insert("CompanyDB".to_string(), SAP_DB.to_string());

        let res = self.client.post(url)
            .json(&body)
            .send().await?;

        if res.status().is_success() {
            let json_res = res.json::<SapSessionModel>().await?;
            Ok(json_res)

        }else{
            Err(Self::handle_error(res, "Login").await)
        }
    }

    // Manejar los errores
    async fn handle_error(res: Response, endpoint: &str)->Box<dyn std::error::Error> {
        let status_code = res.status().as_u16();
        let text = res.text().await.unwrap_or_else(|_| "No se puede lee el cuerpo del mensaje".to_string());
        From::from(format!("Error en {}: [Status {}] - {}", endpoint, status_code, text))
    }

    // Manejar la respuestas
    async fn process_response (&self, res:Response, endpoint: &str)->Result<Value, Box<dyn std::error::Error>> {
        if res.status().is_success() {
            if res.status() == reqwest::StatusCode::NO_CONTENT {
                return Ok(serde_json::json!({
                    "status":  "Success"
                }));
            }
            Ok(res.json().await?)
        }else{
            Err(Self::handle_error(res, endpoint).await)
        }
    }

    // Obtener los datos con get
    pub async fn get_data(&self, endpoint: &str, params: Option<&HashMap<String, String>>)->Result<Value, Box<dyn std::error::Error>>  {

        if let Err(e) = self.login().await {
            return Err(From::from(format!("No se puedo iniciar session {}", e)));
        }

        let url = if endpoint.contains("/b1s/v2/") {
            let base = self.base_url.replace("/b1s/v2","");
            format!("{}{}", base.trim_end_matches("/"), endpoint)
        }else{
            format!("{}/{}", self.base_url.trim_end_matches("/") , endpoint.trim_start_matches("/"))
        };



        let mut request = self.client.get(url);

        if let Some(p) = params {
            request = request.query(&p)
        }

        let res = request.send().await?;

        self.process_response(res, endpoint).await

    }

    // Actualizar los datos
    // pub async fn patch_data(&self, endpoint: &str, body: Value)->Result<Value, Box<dyn std::error::Error>>  {
    //     if let Err(e) = self.login().await {
    //         return Err(From::from(format!("No se puedo iniciar session {}", e)));
    //     }
    //
    //     let url = format!("{}/{}", self.base_url, endpoint.trim_start_matches("/"));
    //
    //
    //
    //     let res = self.client.patch(url)
    //         .json(&body)
    //         .send()
    //         .await?;
    //
    //     self.process_response(res, endpoint).await
    // }

}