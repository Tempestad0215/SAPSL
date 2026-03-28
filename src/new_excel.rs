use crate::models::ItemStockLow;
use rust_xlsxwriter::{ExcelDateTime, Format, FormatBorder, Workbook, XlsxError};
use std::fs;
use std::path::Path;

pub async fn create_excel(items: &Vec<ItemStockLow>, warehouse: &str) ->Result<(), XlsxError>{

    let mut workbook = Workbook::new();


    // Creamos la pgina del excel
    let worksheet = workbook.add_worksheet();

    let date_format = Format::new()
        .set_num_format("dd/mm/yyyy");
    let money_format = Format::new()
        .set_num_format("#,##0.00");

    let header_format = Format::new()
        .set_bold()
        .set_border(FormatBorder::Thin)
        .set_background_color("#D3D3D3");

    let encabezado = ["Codigo", "Descripcion","Id Adicional","Disponible","Compra Minima","Stock Minimo","Stock Maximo","Almacen","Cantidad Ultima Compra","Costo Ultima Compra","Fecha Ultima Compra"];

    // Crear el encabezado
    for (col, texto) in encabezado.iter().enumerate(){
        worksheet.write_with_format(0, col as u16, *texto, &header_format)?;
    }

    // Introducir los datos
    for (row, item) in items.iter().enumerate(){
        let fila = (row + 1) as u32;

        worksheet.write(fila, 0, &item.codigo)?;
        worksheet.write(fila, 1, item.descripcion.clone().unwrap_or_default())?;
        worksheet.write(fila, 2, item.id_adicional.clone().unwrap_or_default())?;
        worksheet.write_with_format(fila, 3, item.disponible.unwrap_or(0.0), &money_format)?;
        worksheet.write_with_format(fila, 4, item.compra_minima.unwrap_or(0.0), &money_format)?;
        worksheet.write_with_format(fila, 5, item.stock_minimo.unwrap_or(0.0), &money_format)?;
        worksheet.write_with_format(fila, 6, item.stock_maximo.unwrap_or(0.0), &money_format)?;
        worksheet.write(fila, 7, &item.almacen)?;
        worksheet.write_with_format(fila, 8, item.cantidad_ultima_compra.unwrap_or(0.0), &money_format)?;
        worksheet.write_with_format(fila, 9, item.costo_ultima_compra.unwrap_or(0.0), &money_format)?;

        if let Some(fecha_str) = &item.fecha_ultima_compra{
            if let Ok(fecha_excel) = ExcelDateTime::parse_from_str(fecha_str){
                worksheet.write_with_format(fila, 10, &fecha_excel, &date_format)?;
            }else{
                worksheet.write(fila, 10, fecha_str)?;
            }
        }else{
            worksheet.write(fila, 10, "")?;
        }
    }

    worksheet.autofit();
    
    // Crear el nombre del archivo
    let filename = format!("reporte-{}.xlsx", warehouse);
    
    // Crear la carpeta si no existe
    let dir_path = Path::new("./assets");

    // Verificar si no existe el directorio para crearlo
    if !dir_path.exists(){
        fs::create_dir_all(dir_path)?;
    }
    
    let save_path = dir_path.join(filename);

    workbook.save(save_path)?;
    println!("Excel generado con {} registros.", items.len());
    
    Ok(())
}