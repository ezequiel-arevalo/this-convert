// Representa la importación de Path el cual representa una ruta del sistema de archivos
// PD: es mas seguro que usar strings sueltos.
use std::path::Path;

fn main() {
    // Forma de declarar variables en rust en este caso actua como un const de JS su valor es inmutable
    let input = Path::new("prueba.png");
    let output = input.with_extension("webp");

    let img = image::open(input).expect("No se pudo abrir la imagen");
    // & representa borrowing, es prestar el valor, no entregarlo.
    img.save(&output).expect("No se pudo guardar la imagen");

    println!("Listo: {}", output.display());
}
