import boto3
import subprocess
import json
import time
import os

def verificar():
    #Se conecta con el bucket S3
    s3 = boto3.client("s3")
    bucket_name = "itbsblock"

    #Carga los datos del json que lleva la info de cuantos archivos cargados tiene cada usuario
    with open('user_controler.json', 'r') as archivo:
        datos = json.load(archivo)

    #Toma la lista de todos los objetos que hay almacenados en el bucket
    response = s3.list_objects_v2(Bucket=bucket_name)

    #Se define la variable found para confirmar que se encuentre un archivo nuevo
    found = False

    #Busca en un rango de hasta 10 nuevos usuarios si hay un archivo de un usuario nuevo y si se encuentra toma sus datos para crear el NFT y actualiza el json
    for i in range(1, 11):
        #Se define la variable nuevo para tener como referencia el nombre del posible nuevo archivo
        nuevo = f"{len(datos)+i}.1.json"

        #Busca dentro de los objetos del bucket si hay alguno cuyo nombre coincida con "nuevo"
        for o in response["Contents"]:

            if o["Key"] == nuevo:
                found = True
                lista = []

                #En caso de que "i" sea superior a 1, se agregan a "lista" los usuarios nuevos que aun no han agregado archivos al bucket
                if len(datos)+1 != len(datos)+i:
                    for j in range(1, i):
                        lista.append({"id": len(datos)+j, "number": 0})
                
                #Se agregan al json los usuarios guardados en "lista" y luego el usuario con el archivo nuevo
                for object in lista:
                    datos.append({"id": object["id"], "number": object["number"]})

                datos.append({"id": len(datos)+1, "number": 1})

                with open('user_controler.json', 'w') as archivo:
                    json.dump(datos, archivo, indent=4)

                #Se trae el archivo json nuevo y toma los datos para mandarlos por comando a rust
                s3.download_file(bucket_name, o["Key"], o["Key"])

                with open(o["Key"], 'r') as archivo:
                    file = json.load(archivo)

                client = f"{file['user']}"
                nro_file = "1"
                nombre = file['name']
                symbol = file['symbol']
                meta = f"https://itbsblock.s3.amazonaws.com/{o["Key"]}"
                image = file['image']
                #Se elimina el archivo de esta máquina
                os.remove(o["Key"])
                break
        #Si found es true, deja de buscar nuevos archivos
        if found:
            break

    #Si aun no se ha encontrado un nuevo archivo, busca si un usuario ya existente tiene uno adicional     
    if not found:
        #Busca un nuevo archivo para cada usuario ya registrado en el json
        for i in range(1, len(datos)+1):
            _nuevo = f"{i}.{(datos[i-1]["number"]+1)}.json"

            #Busca en los objetos del bucket si hay un archivo cuyo nombre corresponda con "_nuevo"
            for o in response["Contents"]:
                if o["Key"] == _nuevo:
                    found = True
                    datos[i-1]["number"] += 1

                    #Actualiza el json con el registro de los archivos de los usuarios
                    with open('user_controler.json', 'w') as archivo:
                        json.dump(datos, archivo, indent=4)

                    #Se trae el archivo json nuevo y toma los datos para mandarlos por comando a rust
                    s3.download_file(bucket_name, o["Key"], o["Key"])

                    with open(o["Key"], 'r') as archivo:
                        file = json.load(archivo)

                    client = f"{file['user']}"
                    nro_file = f"{datos[i-1]["number"]}"
                    nombre = file['name']
                    symbol = file['symbol']
                    meta = f"https://itbsblock.s3.amazonaws.com/{o["Key"]}"
                    image = file['image']
                    #Se elimina el archivo de esta máquina
                    os.remove(o["Key"])
                    break
                
            if found:
                break
    
    #Si se encontro un nuevo archivo, se mandan los datos al codigo de rust para crear el NFT
    if found:
        #Se llama por comando al main de rust y se le pasan los campos necesarios
        resultado = subprocess.run(['cargo', 'run', '--', client, nro_file, nombre, symbol, meta, image], cwd='src', capture_output=True, text=True)
        #Se recibe el resultado que devuelve rust y se separa para tomar los datos de forma individual
        partes = resultado.stdout.split("|")

        #Se usan los datos tomados para crear un nuevo archivo json en el bucket que permite visualizar el NFT en wordpress
        #LEYENDA:
        #partes[0] = id del cliente, partes[1] = nro de archivo del cliente, partes[2] = clave pública del usuario en solana
        #partes[3] = link de la dirección mint del NFT, partes[4] = link de la imagen en el bucket, partes[5] = Hash para conectar con el SAAS
        try:
            archivo_name = f"solana.{partes[0]}.{partes[1]}.json"
            archivo_data = {"user": partes[0], "publickey": partes[2], "mint": partes[3], "image": partes[4], "hash": partes[5]}

            #Se guarda el archivo con el nombre y la data capturada
            with open(archivo_name, 'w') as a:
                json.dump(archivo_data, a, indent=4)

            #Se guarda el archivo en el bucket
            with open(archivo_name, "rb") as f:
                s3.upload_fileobj(f, bucket_name, archivo_name)

            #Se elimina el archivo de esta máquina
            os.remove(archivo_name)

        except:
            print("Error con el archivo ingresado")

#Demonio que se ejecuta cada minuto
while True:
    verificar()
    time.sleep(60)
