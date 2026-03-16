import { clusterApiUrl, Keypair } from "@solana/web3.js";
import { createUmi } from "@metaplex-foundation/umi-bundle-defaults";
import {createNft, mplTokenMetadata} from "@metaplex-foundation/mpl-token-metadata";
import {generateSigner, percentAmount, keypairIdentity} from "@metaplex-foundation/umi";
import bs58 from 'bs58';

//Toma los datos enviados por rust
const args = process.argv.slice(2);
const saasKey = args[0];
const nombre = args[1];
const symb = args[2];
const link = args[3];

(async () => {
    try{
        //Conexion con solana (Abajo se comento como usarlo con mainnet)
        const umi = createUmi(clusterApiUrl("devnet"));
        //const umi = createUmi(clusterApiUrl("mainnet-beta"));

        //Toma el keypair de la wallet del saas a partir de su clave privada
        const secret = bs58.decode(saasKey);
        const senderKeypair = Keypair.fromSecretKey(secret);

        //Se convierte el keypair en uno compatible para realizar transacciones
        const umiKeypair = umi.eddsa.createKeypairFromSecretKey(senderKeypair.secretKey);

        //Se asigna el keypair del wallet del saas como firmante
        const signer = keypairIdentity(umiKeypair);
        umi.use(signer);
        umi.use(mplTokenMetadata());

        //Genera el mint address
        const mint = generateSigner(umi);

        //Se crea el NFT con la wallet del SAAS como dueño y se envia la transaccion a solana con "sendAndConfirm"
        const {signature} = await createNft(umi, {
            mint,
            name: nombre,
            symbol: symb,
            uri: link,
            sellerFeeBasisPoints: percentAmount(0),
            creators: [
                {
                    address: umiKeypair.publicKey,
                    share: 100,
                    verified: true,
                }
            ],
            isMutable: false,
        }).sendAndConfirm(umi);

        //Devuelve el mint al codigo en rust
        console.log(mint.publicKey);
        //console.log("Transaction signature:", bs58.encode(signature));

    } catch(error){
        console.error("Error:", error);
    }
})();