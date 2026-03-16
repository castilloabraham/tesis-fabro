use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

//Estructura del wallet
#[derive(Serialize, Deserialize, Debug)]
pub struct Wallet{
    pub user: String,
    pub owner: String,
    pub private_key: String,
    pub balance: f64,
    pub nfts: Vec<String>,
}

//Funcion para crear un wallet vacio
pub fn create_wallet(user: String, own: String, key: String){

    //Cargar wallets existentes
    let wallet_file = "wallets.json";
    let mut wallets = load_wallets(wallet_file);

    //Busca que el usuario no tenga una wallet
    if let Some(_wallet) = wallets.iter_mut().find(|w| w.user == user){
        print!("\nEl usuario ya tiene wallet\n");
    }else{

        //Se crea el vector de strings vacio
        let nfts: Vec<String> = Vec::new();

        //Crear nueva wallet
        let new_wallet = Wallet{
            user: user,
            owner: own,
            private_key: key,
            balance: 0.0,
            nfts: nfts,
        };
        //Se guarda la nueva wallet en el json
        wallets.push(new_wallet);
        save_wallets(wallet_file, &wallets);
    }
    
}

//funcion para sacar un NFT de una wallet
pub fn remove_nft(token: String, user: String){
    let mut ix = 0;

    let wallet_file = "wallets.json";
    let mut wallets = load_wallets(wallet_file);

    if let Some(indice) = wallets.iter_mut().position(|w| w.user == user){
        ix = indice;
    }else{
        print!("\nWallet no encontrada\n");
    }

    if let Some(wallet) = wallets.iter_mut().find(|w| w.user == user){
        if let Some(tok) = wallet.nfts.iter().position(|t| t == &token){
            wallet.nfts.remove(tok);
        }

        let updated_wallet = Wallet{
            user,
            owner: wallet.owner.clone(),
            private_key: wallet.private_key.clone(),
            balance: wallet.balance.clone(),
            nfts: wallet.nfts.clone(),
        };

        wallets.remove(ix);
        wallets.push(updated_wallet);
        save_wallets(wallet_file, &wallets);
    }
}

//Funcion para agregar un NFT a una wallet
pub fn add_nft(token: String, user: String){

    let mut ix = 0;

    let wallet_file = "wallets.json";
    let mut wallets = load_wallets(wallet_file);

    if let Some(indice) = wallets.iter_mut().position(|w| w.user == user){
        ix = indice;
    }else{
        print!("\nWallet no encontrada\n");
    }

    if let Some(wallet) = wallets.iter_mut().find(|w| w.user == user){

        wallet.nfts.push(token);

        let updated_wallet = Wallet{
            user,
            owner: wallet.owner.clone(),
            private_key: wallet.private_key.clone(),
            balance: wallet.balance.clone(),
            nfts: wallet.nfts.clone(),
        };

        wallets.remove(ix);
        wallets.push(updated_wallet);
        save_wallets(wallet_file, &wallets);

    }

}

//Funcion para verificar que un usuario tenga una wallet
pub fn find_wallet(user: String) -> bool{

    let wallet_file = "wallets.json";

    //Cargar wallets existentes
    let mut wallets = load_wallets(wallet_file);

    if wallets.iter_mut().find(|w| w.user == user).is_some(){
        true
    }else{
        false
    }

}

//Funcion que devuelve la clave privada de un usario
pub fn return_pri(user: String) -> String{

    let wallet_file = "wallets.json";
    let mut wallets = load_wallets(wallet_file);

    //Busca el usuario por su id
    if let Some(wallet) = wallets.iter_mut().find(|w| w.user == user){
        wallet.private_key.clone()
    }else{
        "Wallet no encontrada".to_string()
    }
    
}

//Funcion que devuelve la clave publica de un usario
pub fn return_pu(user: String) -> String{

    let wallet_file = "wallets.json";
    let mut wallets = load_wallets(wallet_file);

    //Busca el usuario por su id
    if let Some(wallet) = wallets.iter_mut().find(|w| w.user == user){
        wallet.owner.clone()
    }else{
        "Wallet no encontrada".to_string()
    }
    
}

//Funcion que actualiza el balance de una wallet
pub fn update_balance(user: String, sol: f64){

    let mut ix = 0;

    let wallet_file = "wallets.json";
    let mut wallets = load_wallets(wallet_file);

    if let Some(indice) = wallets.iter_mut().position(|w| w.user == user){
        ix = indice;
    }else{
        print!("\nWallet no encontrada\n");
    }

    if let Some(wallet) = wallets.iter_mut().find(|w| w.user == user){

        let updated_wallet = Wallet{
            user,
            owner: wallet.owner.clone(),
            private_key: wallet.private_key.clone(),
            balance: sol,
            nfts: wallet.nfts.clone(),
        };

        wallets.remove(ix);
        wallets.push(updated_wallet);
        save_wallets(wallet_file, &wallets);

    }
}

//Funcion que carga las wallets ya existentes (en wallets.json)
fn load_wallets<P: AsRef<Path>>(path: P) -> Vec<Wallet> {
    if !path.as_ref().exists(){
        return Vec::new();
    }

    let data = fs::read_to_string(path).expect("No se pudo leer el archivo");
    serde_json::from_str(&data).unwrap_or_else(|_| Vec::new())
}

//Funcion que guarda las actualizaciones hechas en el json
fn save_wallets<P: AsRef<Path>>(path: P, wallets: &[Wallet]){
    let data = serde_json::to_string(wallets).expect("No se pudo serializar las wallets");
    fs::write(path, data).expect("No se pudo escribir el archivo");
}