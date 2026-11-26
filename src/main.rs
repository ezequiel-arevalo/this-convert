// Representa la importación de Path el cual representa una ruta del sistema de archivos
// PD: es mas seguro que usar strings sueltos.
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Forma de declarar variables en rust en este caso actua como un const de JS su valor es inmutable
    let input = Path::new("prueba.png");
    let output = input.with_extension("webp");

    // ? significa: "si salió bien, seguí; si falló, cortá main y devolvé el error".
    let img = image::open(input)?;
    // & representa borrowing, es prestar el valor, no entregarlo.
    img.save(&output)?;

    println!("Listo: {}", output.display());

    Ok(())
}