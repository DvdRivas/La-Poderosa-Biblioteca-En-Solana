use anchor_lang::prelude::*;
// ID del Solana Program, este espacio se llena automaticamente al haver el "build"
declare_id!("7wjUZq5hwER4pxSE7NBUYqXymEJjrccgG6dFCtE37P5d");

#[program] // Macro que convierte codigo de Rust a Solana. Apartir de aqui empieza tu codigo!
pub mod biblioteca {
    use super::*; // Importa todas los structs y enums definidos fuera del modulo

    pub fn crear_biblioteca(context: Context<NuevaBiblioteca>, nombre: String) -> Result<()> {
        let owner_id = context.accounts.owner.key();

        let libros = Vec::<Pubkey>::new();

        let biblioteca = Biblioteca {
            owner: owner_id,
            nombre: nombre.clone(),
            libros,
        };

        context.accounts.biblioteca.set_inner(biblioteca);

        msg!(
            "Biblioteca {}, creada exitosamente!. Owner id: {}",
            nombre.clone(),
            owner_id
        ); // Log de verificacion

        Ok(()) // Representa una transaccion exitosa
    }

    pub fn agregar_libro(
        context: Context<NuevoLibro>,
        nombre_biblioteca: String,
        nombre: String,
        paginas: u16,
    ) -> Result<()> {
        let libro = Libro {
            nombre_biblioteca,
            nombre: nombre.clone(),
            paginas,
            disponible: true,
        };

        context.accounts.libro.set_inner(libro);

        context
            .accounts
            .biblioteca
            .libros
            .push(context.accounts.libro.key());

        msg!(
            "Libro {}, creado exitosamente, en la biblioteca {}!. Owner id: {}",
            nombre.clone(),
            context.accounts.biblioteca.nombre,
            context.accounts.owner.key()
        ); // Log de verificacion

        Ok(()) // Transaccion exitosa
    }

    pub fn eliminar_libro(context: Context<EliminarLibro>, _nombre: String) -> Result<()> {
        let libros = &mut context.accounts.biblioteca.libros;

        let pos = libros
            .iter()
            .position(|&x| x == context.accounts.libro.key())
            .ok_or(Errores::LibroNoExiste)?;

        libros.remove(pos);

        msg!(
            "Libro '{}' eliminado exitosamente de la biblioteca {}!. Owner id: {}",
            _nombre,
            context.accounts.biblioteca.nombre,
            context.accounts.owner.key()
        );

        Ok(())
    }

    //////////////////////////// Instruccion: Ver Libros /////////////////////////////////////

    //////////////////////////// Instruccion: Alternar Estado /////////////////////////////////////

    pub fn alternar_estado(context: Context<ModificarLibro>, nombre: String) -> Result<()> {
        let estado = context.accounts.libro.disponible;
        let nuevo_estado = !estado;

        context.accounts.libro.disponible = nuevo_estado;

        msg!(
            "El libro: {} ahora tiene un valor de disponibilidad: {}",
            nombre,
            nuevo_estado
        );

        Ok(())
    }

}

#[error_code]
pub enum Errores {
    #[msg("Error, no eres el propietario de la biblioteca que deseas modificar")]
    NoEresElOwner,
    #[msg("Error, el libro con el que deseas interactuar no existe")]
    LibroNoExiste,
    #[msg("Error, el libro que deseas eliminar no pertenece a esa biblioteca")]
    LibroNoPertenece,
}
// =================================================================================================
//=====================================CUENTAS========================================================
//======================================================================================================

#[account] // Especifica que el strcut es una cuenta que se almacenara en la blockchain
#[derive(InitSpace)] // Genera la constante INIT_SPACE y determina el espacio de almacenamiento necesario
pub struct Biblioteca {
    // Define la Biblioteca
    owner: Pubkey, // Pubkey es un formato de llave publica de 32 bytes

    #[max_len(60)] // Cantidad maxima de caracteres del string: nombre
    nombre: String,

    #[max_len(10)] // Tamaño maximo del vector libros
    libros: Vec<Pubkey>,
}

/*
Struct interno o secundario (No es una cuenta). Se define por derive y cuenta con los siguientes atributos:
    * AnchorSerialize -> Permite guardar el struct en la cuenta 
    * AnchorDeserialize -> Permite leer su contenido desde la cuenta 
    * Clone -> Para copiar su contenido o valores 
    * InitSpace -> Calcula el tamaño necesario para ser almacenado en la blockchain
    * PartialEq -> Para usar sus valores y compararlos con "=="
    * Debug -> Para mostrarlo en log con ":?" o ":#?"
*/
#[account]
#[derive(InitSpace)]
pub struct Libro {
    #[max_len(60)]
    nombre_biblioteca: String,

    #[max_len(60)]
    nombre: String,

    // Los siguientes datos no rquieren de max_len porque ya estan definidos (numero de 16 bits y false o true)
    paginas: u16,

    disponible: bool,
}

//======================================================================================================
//========================================CONTEXTOS======================================================
//======================================================================================================

// Creacion de los contextos para las instrucciones (funciones)
#[derive(Accounts)] // Especifica que este struct describe las cuentas que se requieren para determinada instruccion
pub struct NuevaBiblioteca<'info> {
    // contexto de la instruccion
    #[account(mut)]
    pub owner: Signer<'info>, // Se define que el owner como el que pagara la transaccion, por eso es mut, para que cambie el balance de la cuenta

    #[account(
        init, // Inidica que al llamar la instruccuion se creara una cuenta
        // puede ser remplazado por "init_if_needed" para que solo se cree una vez por caller
        payer = owner, // Se especifica que quien paga el llamado a la instruccion, en este caso llama la instruccion 
        space = Biblioteca::INIT_SPACE + 8, // Se calcula el espacio requerido para almacenar el Solana Program On-Chain
        seeds = [b"biblioteca", owner.key().as_ref()], // Se especifica que la cuenta es una PDA que depende de un string y el id del owner
        bump // Metodo para determinar el el id de la biblioteca en base a lo anterior 
    )]
    pub biblioteca: Account<'info, Biblioteca>, // Se especifica que la cuenta creada (PDA) almacenara la biblioteca

    pub system_program: Program<'info, System>, // Programa necesario para crear la cuenta
}

// Contexto para la creacion y modificacion de libros
#[derive(Accounts)]
// Especifica que este struct se requiere para todas las instrucciones relacionadas con la creacion o modificacion de Libro
#[instruction(nombre_biblioteca: String, nombre: String, paginas: u16)]
pub struct NuevoLibro<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        init_if_needed, 
        payer = owner, 
        space = Libro::INIT_SPACE + 8,
        seeds = [b"libro", nombre.as_bytes(), owner.key().as_ref()],
        bump
    )]
    pub libro: Account<'info, Libro>,

    #[account(mut)]
    pub biblioteca: Account<'info, Biblioteca>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct EliminarLibro<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    #[account(
        mut,
        close = owner,
        constraint = libro.nombre_biblioteca == biblioteca.nombre @ Errores::LibroNoPertenece
    )]
    pub libro: Account<'info, Libro>,

    #[account(mut)]
    pub biblioteca: Account<'info, Biblioteca>,
}

#[derive(Accounts)]
// Especifica que este struct se requiere para todas las instrucciones relacionadas con la creacion o modificacion de Libro
pub struct ModificarLibro<'info> {
    pub owner: Signer<'info>,

    #[account(mut)]
    pub libro: Account<'info, Libro>,
}
