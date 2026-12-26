# ADR 0019: A engine (Stockfish) é baixada a pedido do usuário, não embarcada

- Estado: aceita pelo dono (2026-12-24)
- Substitui, no que toca ao Stockfish: ADR 0018 (itens "Stockfish embarcado" e D4009, D4017)

## Contexto

O Stockfish 19 tem 103 MB (a rede neural NNUE vai dentro do executável); os
pacotes alfa têm 26 MB. Embarcar o Stockfish multiplicaria o download por cinco
para todo usuário, inclusive quem já tem engine. O dono decidiu que a engine é
**baixada na primeira execução, mediante pedido explícito**.

## Decisão

1. Os pacotes (`.tar.gz`, `.deb`, AppImage) **não** levam engine. Continuam
   levando os *seeds* pequenos: base SI4 de exemplo e livro Polyglot.
2. A tela de boas-vindas oferece o botão "Baixar o Stockfish", dizendo antes o
   tamanho (81 MB para baixar, 103 MB em disco), a origem (`github.com`, release
   oficial `sf_19`), a licença (GPL-3.0-or-later) e os autores. **Nada é baixado
   sem o clique.** Sem rede, recusado ou com falha, o app funciona (aviso, nunca
   impedimento).
3. Integridade, nesta ordem e sem exceção: HTTPS (só `https`, redirecionamentos
   só para `https`); arquivo gravado num temporário na pasta de destino; tamanho
   e SHA-256 do arquivo conferidos **antes** de ler qualquer byte dele; extração
   de um único membro, com o SHA-256 do programa conferido de novo; só então a
   permissão de execução e o `rename` sem substituir. Se algo não bater, apaga-se
   tudo, avisa-se e não se tenta de novo em silêncio.
4. URL, tamanhos e SHA-256 ficam numa **tabela única**
   (`mychess-app::engine_download::sources`), em que a troca de versão acontece.
5. O download é um `Effect` com progresso e cancelamento. O HTTP vive em
   `mychess-online` (`download`), que já tem `reqwest` com `rustls`/`ring`; o
   SHA-256 usa o `ring`. **Nenhuma dependência nova.**
6. Privacidade: a requisição leva só `User-Agent: MyChess`.
7. Build `universal`: a engine escolhe o conjunto de instruções em tempo de
   execução (substitui a detecção de CPU da D4009).
8. Só Linux x86-64 tem entrada na tabela por enquanto (o resto do sistema não
   oferece botão).

## Consequências

- Primeira execução **faz uma requisição de rede, mas só a pedido** (a D4027
  passa a valer como "sem rede por conta própria").
- Como o MyChess não distribui o binário, a oferta de código-fonte da GPL é a do
  projeto de origem; o app grava ao lado do programa a licença, os autores e um
  `SOURCE.txt`.
- Atualizar o Stockfish é mudar uma entrada da tabela (e `packaging/templates/`).
