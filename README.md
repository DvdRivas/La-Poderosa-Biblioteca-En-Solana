# Correcciones realizadas:
* Se reemplazo: #[instruction(nombre: String)] por #[instruction(nombre_biblioteca: String, nombre: String, paginas: u16)]. Es necesario declarar todos los parametros de la instruccion. 
* Se creo un nuevo contexto ModificarLibro para la funcion alternarEstado