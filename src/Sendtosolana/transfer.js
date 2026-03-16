import { clusterApiUrl, Keypair, Connection, PublicKey } from "@solana/web3.js";
import { getOrCreateAssociatedTokenAccount, TOKEN_PROGRAM_ID, ASSOCIATED_TOKEN_PROGRAM_ID, transfer } from "@solana/spl-token";
import bs58 from 'bs58';

//Toma los datos enviados por rust
const args = process.argv.slice(2);
const saasKey = args[0];
const mint = args[1];
const toKey = args[2];

(async () => {

    //Se conecta con solana (Abajo se comento como usarlo con mainnet)
    const connection = new Connection(clusterApiUrl("devnet"));
    //const connection = new Connection(clusterApiUrl("mainnet-beta"));

    //Toma el keypair de la wallet del saas a partir de su clave privada
    const secret = bs58.decode(saasKey);
    const fromKeypair = Keypair.fromSecretKey(secret);

    //Se buscan las claves en Solana tanto del mint como del usuario
    const mintAddres = new PublicKey(mint);
    const toPublickey = new PublicKey(toKey);

    //Se verifica que la wallet del saas y la del usuario tengan un token account que permita recibir tokens, en caso de que no, se crea
    let from_token_account = await get_tokenaccount(connection, fromKeypair, mintAddres, fromKeypair.publicKey);
    let to_token_account = await get_tokenaccount(connection, fromKeypair, mintAddres, toPublickey);

    //Transfiere el NFT a la wallet del usuario
    try{
        await transfer_tokens(fromKeypair, connection, 1, to_token_account, from_token_account);
    }catch(error){
        console.log(error);
    }
    
})();

//Funcion que transfiere el NFT
async function transfer_tokens(wallet, connection, amount, reciver_token_account, from_token_account) {
    
    const transfer_trx = await transfer(
        connection,
        wallet,//Keypair del que paga
        from_token_account.address,//Origen
        reciver_token_account.address,//Destino
        wallet,//Dueño
        amount,//Cantidad de tokens
        [wallet],
        false,
        TOKEN_PROGRAM_ID
    );

    console.log(transfer_trx);
}

//Buscar el token account asociado
async function get_tokenaccount(connection, payer, _mint, pubkey) {
    const retries = 5;
    for(let i = 0; i<retries; i++){
        try{
            let token_account = await getOrCreateAssociatedTokenAccount(
                connection,
                payer,
                _mint,
                pubkey,//owner
                false,//allow owner off curve
                'finalized',//commitment
                null,//confirmoptions
                TOKEN_PROGRAM_ID,
                ASSOCIATED_TOKEN_PROGRAM_ID
            );
            return token_account
        }catch(error){
            if (i===retries-1)throw error;
            await new Promise(resolve => setTimeout(resolve, 10000));
        }
    }
}