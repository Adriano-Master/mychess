# Início do programa (spec M9-4): boas-vindas, dica do dia e avisos de partida.

menu-help-tip = Dica do dia

start-welcome-title = Bem-vindo ao MyChess
start-welcome-intro = O MyChess guarda seus arquivos numa pasta que você pode ver e usar. Escolha abaixo o idioma da interface; você pode mudar depois no menu Visualizar.
start-welcome-language = Idioma
start-welcome-folder = Sua pasta MyChess: { $path }
start-welcome-subfolders = Engine guarda engines de xadrez, Databases guarda suas coleções de partidas e Books guarda livros de aberturas. O programa nunca apaga nem sobrescreve nada dentro dela.
start-welcome-preparing = Preparando a pasta...
start-welcome-no-folder = O programa não encontrou a sua pasta pessoal, então a pasta MyChess não foi criada. O resto funciona normalmente.
start-welcome-problem-file = Há um arquivo no caminho, então esta pasta não foi criada: { $path }
start-welcome-problem-create = Não foi possível criar esta pasta: { $path }
start-welcome-engine-found = Engine encontrada na pasta Engine: { $name }. Ela será adicionada à sua lista de engines.
start-welcome-engine-none = Ainda não há engine na pasta Engine. Coloque um programa de engine lá ou adicione uma em Ferramentas > Engines.
start-welcome-portable = Modo portátil: as preferências e os dados ficam ao lado do programa.
start-welcome-go = Começar

start-show-tip = Mostrar uma dica quando o MyChess iniciar
start-tip-title = Dica do dia
start-tip-number = Dica { $number } de { $total }
start-tip-previous = Anterior
start-tip-next = Próxima
start-tip-close = Fechar

start-notice-portable-not-writable = Modo portátil desligado: não é possível gravar na pasta ao lado do programa ({ $path }).
start-notice-portable-unavailable = Modo portátil desligado: a pasta do programa é desconhecida.
start-notice-no-home = A pasta pessoal é desconhecida: a pasta MyChess não foi criada.
start-notice-folder-problem = Não foi possível preparar a pasta MyChess: { $path }
start-notice-seed-problem = Não foi possível copiar os arquivos de exemplo ({ $path }). O programa funciona sem eles.

tip-1 = Aperte F1 a qualquer momento para abrir o manual no capítulo que corresponde ao que você está fazendo.
tip-2 = Arraste uma partida da lista de partidas para a aba de outra base para copiá-la para lá.
tip-3 = Ctrl+Tab (Cmd+Tab no macOS) vai para a próxima base aberta. Até oito bases e a Clipbase podem ficar abertas ao mesmo tempo.
tip-4 = A Clipbase é uma base de rascunho sempre aberta. Use Editar > Copiar partida para a Clipbase para juntar num só lugar partidas de várias bases.
tip-5 = A barra de espaço liga e desliga a análise da engine principal, e F2, F3 e F4 iniciam as engines atribuídas a essas teclas.
tip-6 = Ferramentas > Engines adiciona engines UCI e XBoard, procura as que estão instaladas no computador e importa o arquivo engines.dat do Scid.
tip-7 = Abra o painel Árvore de aberturas em Visualizar > Painéis para ver como as partidas da sua base continuam a partir da posição atual, e o painel Livros de abertura para livros Polyglot.
tip-8 = Jogar > Nova partida Chess960 começa de qualquer uma das 960 posições iniciais, numeradas de 0 a 959. O número 518 é a posição usual.
tip-9 = Visualizar > Tema abre uma janela para escolher o tema, o tabuleiro, as peças e a cor de realce, com prévia ao vivo.
tip-10 = Ctrl+F (Cmd+F no macOS) vira o tabuleiro.

start-download-offer = O { $name } { $version } não está instalado. Você pode baixá-lo agora: { $archive } MB para baixar ({ $disk } MB em disco) de { $host }. O { $name } é software livre ({ $license }) de { $authors }. Nada é baixado sem você apertar o botão, e o arquivo é conferido com um SHA-256 fixo antes de ser usado. O MyChess funciona sem ele e você pode usar qualquer outra engine.
start-download-button = Baixar o { $name }
start-download-progress = Baixando o { $name }: { $done } de { $total } MB
start-download-progress-unknown = Baixando o { $name }: { $done } MB
start-download-verifying = Conferindo e instalando o { $name }...
start-download-cancel = Cancelar
start-download-done = O { $name } foi instalado e está sendo adicionado às suas engines.
start-download-failed = O download não funcionou: { $reason } Você pode tentar de novo ou adicionar uma engine em Ferramentas > Engines.

engine-download-error-unsupported = Não há engine oferecida para este sistema.
engine-download-error-network = A conexão falhou ou foi interrompida.
engine-download-error-status = O servidor recusou o pedido.
engine-download-error-cancelled = O download foi cancelado.
engine-download-error-mismatch = O arquivo não bateu com a soma de verificação esperada; foi apagado e não foi usado.
engine-download-error-corrupt = O arquivo baixado está danificado.
engine-download-error-io = Não foi possível salvar o arquivo na sua pasta MyChess.

start-notice-engine-installed = Engine instalada: { $path }
start-notice-engine-download-failed = Não foi possível baixar a engine. O programa funciona sem ela.
