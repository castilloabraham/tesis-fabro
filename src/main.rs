mod modulos;

use std::env;
use modulos::solana_manager::{send_to_solana, transfer_nft, create_solana_account, get_account_balance};
use modulos::wallet_manager::{find_wallet, create_wallet, return_pri, return_pu, add_nft, remove_nft, update_balance};
use modulos::utils::hash_nft;
use solana_sdk::signer::Signer;

fn main(){

    //Toma los datos provenientes de python (amazon.py)
    let args: Vec<String> = env::args().collect();

    //Se toma el id del saas y se dividen en variables los datos tomados desde python
    let saas = "SAAS";
    let client_id = &args[1];
    let nro_archivo = &args[2];
    let name = &args[3];
    let symbol = &args[4];
    let meta_uri = &args[5];
    let image_uri = &args[6];

    //Se divide el nombre para poder usar el formato en el hash
    let partes: Vec<&str> = name.split('.').collect();
    let formato = partes.last().unwrap_or(&"");

    //Se toman las claves (publica y privada) del saas
    let saaskey = return_pri(saas.to_string());
    let saaspub = return_pu(saas.to_string());

    //Se busca si el usuario tiene una wallet
    if !find_wallet(client_id.clone()){

        //Se generan el par de claves de Solana y se crea un wallet nuevo para el usuario tomando id del usuario y las claves publicas y privadas en base58
        let userkeypair = create_solana_account();
        create_wallet(client_id.clone(), userkeypair.pubkey().to_string(), userkeypair.to_base58_string());

    }

    //Se toman las claves del usuario
    let userpublickey = return_pu(client_id.clone());
    let userprivatekey = return_pri(client_id.clone());

    //Crea el nft y captura el mint, usa los datos: clave privada del saas, nombre del archivo, simbolo y el link a su metadata
    let mint = send_to_solana(&saaskey, name, symbol, meta_uri);

    //Agrega NFT a la wallet del saas, tomando el mint del NFT y el id del saas ("SAAS")
    add_nft(mint.clone(), saas.to_string());

    //Transfiere el NFT al usuario, usando la clave privada del saas, el mint del NFT y clave publica del usuario
    transfer_nft(&saaskey, &mint, &userpublickey);

    //Actualiza el balance de la wallet del saas
    let balance = get_account_balance(&saaspub);
    let wallet_balance = (balance/1_000_000_000) as f64;
    update_balance(saas.to_string(), wallet_balance);

    //Transferencia del NFT en la wallet interna (se saca de la wallet del saas y se agrega a la del usuario)
    add_nft(mint.clone(), client_id.clone());
    remove_nft(mint.clone(), saas.to_string());

    //Se crea el hash con el nombre del archivo, su ubicacion en el bucket, numero de archivo, clave publica y privada del usuario y el mint del NFT
    let arch = format!("{}.{}.{}", client_id.clone(), nro_archivo.clone(), formato);
    let hash = hash_nft(arch, image_uri.clone(), nro_archivo.clone(), userpublickey.clone(), userprivatekey.clone(), mint.clone());

    //Se crea el link en donde se puede ver el NFT en solana (Abajo se comento como usarlo con mainnet)
    let mint_link = format!("https://explorer.solana.com/address/{}?cluster=devnet", mint);
    //let mint_link = format!("https://explorer.solana.com/address/{}", mint);

    //Se devuelve la informacion necesaria al codigo de python
    print!("{}|{}|{}|{}|{}|{}", client_id.clone(), nro_archivo, userpublickey, mint_link, image_uri, hash)

}