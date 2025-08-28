use std::fs::File;
use std::io::prelude::*;


/* fn main() {

    let mut arquivo = File::open("anotacoes.txt").expect("Não conseguiu ler o arquivo");
    let mut content = String::new();

    arquivo.read_to_string(&mut content).expect("Não conseguiu ler o arquivo");

    println!("Conteúdo do arquivo: {}", content);


}
 */

 fn main(){
    let mut arquivo = File::create("testando.txt").expect("Erro ao criar o arquivo");
    arquivo.write_all(b"Testando escrita em arquivo").expect("Erro ao escrever no arquivo");
    println!("Arquivo criado e texto escrito com sucesso!");
 }