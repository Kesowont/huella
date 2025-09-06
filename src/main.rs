use libloading::{Library, Symbol};

type OpenDeviceFn = unsafe extern "system" fn(i32, i32, i32) -> i32;
type LinkDeviceFn = unsafe extern "system" fn(u32) -> i32;
type CloseDeviceFn = unsafe extern "system" fn() -> i32;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Ajusta el nombre según arquitectura: "fpengine.dll" o "fpcorex64.dll"
    let lib = unsafe { Library::new("fpengine.dll") }?;

    let open_device: Symbol<OpenDeviceFn> = unsafe { lib.get(b"OpenDevice") }?;
    let link_device: Symbol<LinkDeviceFn> = unsafe { lib.get(b"LinkDevice") }?;
    let close_device: Symbol<CloseDeviceFn> = unsafe { lib.get(b"CloseDevice") }?;

    let ok = unsafe { open_device(0, 0, 0) };
    if ok != 1 {
        eprintln!("OpenDevice falló");
        return Ok(());
    }

    let linked = unsafe { link_device(0) }; // password=0 por defecto
    if linked != 1 {
        eprintln!("LinkDevice falló");
        unsafe { close_device(); }
        return Ok(());
    }

    println!("¡Conexión OK con el lector!");
    unsafe { close_device(); }
    Ok(())
}
