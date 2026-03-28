use crate::sap_client::SapServiceModel;
use calamine::{open_workbook, DataType, Reader, Xlsx};
use serde_json::json;

pub async fn read_data()->Result<(),Box<dyn std::error::Error>> {
    // Buscamos la ruta del archivo para subir los datos
    let path = r"C:/Users/soporte/Downloads/stock_ALM1.xlsx";

    // Hacer la instanacia
    let sap = SapServiceModel::new(None)?;

//     Leer los datos
    let mut workbook:Xlsx<_> = open_workbook(path)?;

    // Obt
    if let Some(Ok(range)) = workbook.worksheet_range_at(0){
        println!("Leyenedo hoja con {} filas y {} columnas", range.get_size().0, range.get_size().1);

        let batch_size = 10;
        let row:Vec<_> = range.rows().skip(1).collect();

        for chunk in row.chunks(batch_size) {
            for row in chunk {
                let codigo = row.get(0).map(|c| c.get_string()).unwrap_or_default();
                let min_stock = row.get(4).and_then(|c| c.get_float()).unwrap_or(0.0);
                let max_stock = row.get(5).and_then(|c| c.get_float()).unwrap_or(0.0);
                let min_compra = row.get(6).and_then(|c| c.get_float()).unwrap_or(0.0);


                let body = json!({
                    "ItemWarehouseInfoCollection": [
                        {
                            "WarehouseCode": "ALM1",
                            "MinimalStock": min_stock,
                            "MaximalStock": max_stock,
                            "MinimalOrder": min_compra,
                        }
                    ]
                });

                let endpoint = format!("Items('{}')", codigo.unwrap_or("Desconocido"));
                match sap.patch_data(&endpoint, body).await {
                    Ok(_) => println!("✅ Item {} actualizado", codigo.unwrap_or("Desconocido")),
                    Err(e) => eprintln!("❌ Error en Item {}: {}", codigo.unwrap_or("Desconocido"), e),
                }

            }
            // Espera entre lotes para no saturar el Service Layer
            println!("Esperando 2 minuto para el siguiente lote...");
            tokio::time::sleep(std::time::Duration::from_mins(3)).await
        }
    }

    Ok(())

}