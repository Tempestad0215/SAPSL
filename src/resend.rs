use resend_rs::types::{CreateAttachment, CreateEmailBaseOptions, EmailTemplate};
use resend_rs::Resend;
use serde_json::json;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub async fn send_email(warehouse: &str, total_items: &usize) -> Result<(), Box<dyn std::error::Error>> {


    // 1. Agregamos el '&' al tipo: &[&str] (un slice de referencias a texto)
    let to: Vec<String> = match warehouse {
        "ALM1" => vec![ // <--- El '&' aquí es la clave
            "tecnologia@depositoferretero.com".to_string(),
            "aduran@depositoferretero.com".to_string(),
            "inventariopp@depositoferretero.com".to_string(),
            "compras@depositoferretero.com".to_string(),
        ],
        "ALM2" => vec![ // <--- Aquí también
            "tecnologia@depositoferretero.com".to_string(),
            "aduran@depositoferretero.com".to_string(),
            "inventariopp@depositoferretero.com".to_string(),
            "comprasbavaro@depositoferretero.com".to_string(),
        ],
        _ => vec!["tecnologia@depositoferretero.com".to_string()]
    };

    let resend = Resend::new("re_4jFxQv4N_JAyRmuJkhkvfDkzyyKPNK4xJ");

    let from = "Deposito Ferretero <DepositoMailer@ggapp.dev>";
    let subject = "Alerta de Inventario";

    // Obtener el nombre de archivo por almacen
    let filename = format!("reporte-{}.xlsx", warehouse);
    let path = Path::new("./assets").join(&filename);

    // Leer el contenido del archivo excel binario
    let file_content = fs::read(&path).map_err(|e| {
        format!("No se puede leer el archivo en {:?}: {}", path, e)
    });

    let attachment = CreateAttachment::from_content(file_content?)
        .with_filename(&filename);

    let mut template_data = HashMap::new();
    template_data.insert("TOTAL_ITEMS".to_string(), json!(total_items) );
    template_data.insert("WAREHOUSE".to_string(), json!(warehouse));


    let template = EmailTemplate::new("stock_low")
        .with_variables(template_data);

    let email = CreateEmailBaseOptions::new(
        from,
        to,
        subject,
    ).with_template(template)
        .with_attachment(
        attachment,
    );

    match resend.emails.send(email).await {
        Ok(res) => println!("📧 Email enviado exitosamente. ID: {}", res.id),
        Err(e) => eprintln!("❌ Error de Resend: {}", e),
    }


    Ok(())
}