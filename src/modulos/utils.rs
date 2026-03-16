//use std::fs;
//use std::path::Path;
use sha2::{Sha256, Digest};

//funcion hash que une los datos en un solo string y crea el hash que servira de identificador dentro del sistema 
pub fn hash_nft(archivo: String, ubi: String, num_arch: String, publi: String, pri: String, mint: String) -> String{
    let datos = format!("{}{}{}{}{}{}", archivo, ubi, num_arch, publi, pri, mint);
    let mut hash = Sha256::new();
    hash.update(datos);
    format!("{:x}", hash.finalize())
}