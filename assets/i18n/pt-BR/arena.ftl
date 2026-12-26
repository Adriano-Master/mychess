# Torneios Arena do Lichess (spec m8-13). Sem equivalente no Scid: o torneio
# do Scid é entre engines (ver tournament.ftl).
# A fatia b traz os textos da máquina de estados; a janela da fatia c
# acrescenta os seus.

menu-online-arena = Torneio Arena...
menu-online-arena-create = Criar torneio Arena...
menu-online-arena-leave = Pausar ou sair do torneio

# O que o usuário está fazendo
arena-state-none = Nenhum torneio
arena-state-loading = Carregando...
arena-state-viewing = Não inscrito
arena-state-joining = Entrando...
arena-state-registered = Inscrito
arena-state-waiting = Aguardando emparelhamento...
arena-state-playing = Jogando uma partida do torneio
arena-state-paused = Em pausa
arena-state-ended = Torneio terminado

# Recusas
arena-refused-bad-ref = Isto não é um link nem um id de torneio.
arena-refused-swiss = Torneios Suíços ainda não são suportados.
arena-refused-game-link = Isto é uma partida; use "Observar partida".
arena-refused-no-arena = Nenhum torneio está aberto.
arena-refused-time-control = O MyChess não joga este ritmo; você só pode acompanhar este torneio.
arena-refused-variant = O MyChess não joga esta variante; você só pode acompanhar este torneio.
arena-refused-team-battle = Torneios por equipes não são suportados.
arena-refused-finished = Este torneio terminou.
arena-refused-scope-missing = Este token não pode entrar em torneios. Use "Autorizar torneios..." para permitir.
arena-refused-game-in-progress = Termine a partida primeiro.
arena-refused-events-not-ready = Ainda sem conexão com o Lichess; a próxima partida não chegaria.
arena-refused-too-many-joins = Tentativas demais seguidas; espere um pouco.
arena-refused-form = Confira os campos marcados no formulário.
arena-refused-wrong-state = Isto não pode ser feito agora.

# Avisos
arena-notice-joined = Você está no torneio.
arena-notice-paused = Você está em pausa; seus pontos ficam guardados.
arena-notice-left = Você saiu do torneio.
arena-notice-pause-not-over = Sua pausa ainda não terminou.
arena-notice-wrong-entry-code = Senha ou código de entrada incorreto.
arena-notice-restrictions = Você não atende às condições de entrada deste torneio.
arena-notice-not-allowed = O Lichess não deixa esta conta entrar em arenas.
arena-notice-too-many-joins = Você está entrando em torneios demais ao mesmo tempo.
arena-notice-withdrawn-no-move = Você foi retirado do torneio por não jogar. Toque em Retomar.
arena-notice-paused-unplayable = O organizador mudou o relógio para um ritmo que o MyChess não joga: você foi pausado.
arena-notice-pairing-stuck = Não consigo me registrar para o emparelhamento; verifique a conexão.
arena-notice-created = Torneio criado.
arena-notice-create-uncertain = A resposta não chegou. Verifique em lichess.org se o torneio existe antes de tentar de novo.
arena-notice-saved = Torneio salvo.
arena-notice-terminated = Torneio encerrado.
arena-notice-not-the-creator = Só quem criou o torneio pode fazer isto.
arena-notice-forbidden = O Lichess não deixa esta conta entrar em torneios.
arena-notice-not-found = Torneio não encontrado.

# Janela do torneio (fatia c)
pane-arena = Torneio Lichess
arena-empty = Nenhum torneio. Abra um pelo menu Online.
arena-tab-info = Torneio
arena-tab-standing = Classificação
arena-tab-games = Partidas

arena-open-title = Abrir um torneio
arena-open-field = Link ou id do torneio
arena-open-button = Ver torneio

arena-state-created = Começa em { $time }
arena-state-started = Em andamento, faltam { $time }
arena-state-finished = Terminado

arena-pace-not-playable = O MyChess não joga este ritmo (menos de 8 minutos de duração estimada). Você pode acompanhar, mas não entrar. Ritmos jogáveis: 8+0, 10+0, 6+3, 5+5, 15+10...
arena-variant-unsupported = Esta variante não é suportada: só acompanhar.
arena-team-battle-unsupported = Batalhas de equipes não são suportadas: só acompanhar.

arena-join = Entrar
arena-pause = Pausar
arena-resume = Retomar
arena-leave = Sair do torneio
arena-forget = Parar de acompanhar
arena-refresh = Atualizar
arena-updated-ago = Atualizado há { $secs } s
arena-stale = Sem atualização há { $secs } s.
arena-copy-link = Copiar o link
arena-terminate = Encerrar torneio
arena-terminate-confirm = Isto encerra o torneio para todos os jogadores.
arena-quit-confirm = Há uma partida de torneio em andamento. Fechar o MyChess não a encerra: seu relógio continua correndo no Lichess.
arena-quit-warning = Em torneio, perder por tempo conta como derrota.
arena-confirm-title = Confirmar
arena-confirm-yes = Sim
arena-confirm-no = Não

arena-password-title = Senha ou código de entrada
arena-password-hint = Se o organizador deu uma senha ou código, digite-o. Deixe em branco se não houver.
arena-password-field = Senha ou código

arena-waiting = Aguardando emparelhamento... { $time }
arena-waiting-others = Esperando outros jogadores.
arena-pairings-closed = Emparelhamentos encerrados; o torneio termina em { $time }.
arena-first-move = Faça seu primeiro lance em { $secs } s ou você sai do torneio.
arena-paused = Você está em pausa; seus pontos ficam guardados.
arena-registered = Você está inscrito. Os emparelhamentos começam com o torneio.
arena-playing = Você está jogando uma partida do torneio.
arena-berserk = Berserk
arena-berserk-tip = Reduz seu tempo pela metade para ganhar um ponto extra se vencer
arena-your-rank = Sua posição: #{ $rank } de { $total }, { $score } pontos

arena-info-by = Por { $name }
arena-info-clock = { $clock }, { $minutes } min, { $players } jogadores
arena-info-variant = Variante: { $variant }
arena-info-rated = Valendo rating
arena-info-casual = Amistoso
arena-info-berserk = Berserk permitido
arena-info-private = Exige senha ou código
arena-conditions = Condições de entrada
arena-condition-line = "{ $condition }": { $verdict }
arena-reauth = Este token não pode entrar nem criar torneios.
arena-reauth-button = Autorizar torneios...
arena-scope-checkbox = Também permitir entrar e criar torneios Arena
arena-scope-help = Permite que o MyChess entre em torneios e crie torneios em seu nome. Não permite jogar lances.

arena-col-rank = #
arena-col-player = Jogador
arena-col-rating = Rating
arena-col-score = Pontos
arena-streak = sequência
arena-row-paused = em pausa
arena-page-label = Página { $page } de { $total }
arena-page-prev = Anterior
arena-page-next = Próxima
arena-page-mine = Minha página
arena-standing-limit = Só os 50 primeiros jogadores podem ser percorridos aqui.
arena-games-note = O Lichess só lista as partidas dos primeiros colocados.
arena-featured = Partida em destaque
arena-duel-line = { $white } ({ $white_rating }) x { $black } ({ $black_rating })
arena-watch = Observar
arena-final-title = Resultado final
arena-final-you = Você terminou em #{ $rank } com { $score } pontos (desempenho { $perf }).
arena-final-incomplete = Faltam algumas linhas do resultado.

arena-bar-tournament = { $name }, #{ $rank }
arena-bar-tournament-nopos = { $name }
arena-reauth-help = Copia o link que cria um token com o escopo de torneios. Saia da conta, crie o token e conecte de novo.

# Criar e editar um torneio (fatia d)
arena-create-title = Criar torneio Arena
arena-edit-title = Editar o torneio
arena-create-name = Nome
arena-create-name-hint = Em branco: o Lichess escolhe um nome
arena-create-clock = Tempo por jogador
arena-create-increment = Incremento
arena-create-preset = Predefinições
arena-create-minutes = Duração
arena-create-minutes-value = { $minutes } min
arena-clock-none = Sem relógio
arena-clock-secs = { $secs } s
arena-clock-mins = { $mins } min
arena-increment-value = { $secs } s
arena-create-start = Início
arena-create-start-in = Daqui a alguns minutos
arena-create-start-at = Em data e hora (UTC)
arena-create-start-field = AAAA-MM-DD HH:MM
arena-create-preview = Começa às { $start } UTC; termina às { $end } UTC. Cada jogador consegue jogar cerca de { $games } partidas.
arena-create-preview-approx = Os horários vêm do relógio deste computador e são aproximados: o servidor usa o dele.
arena-create-playable = Você poderá jogar este torneio pelo MyChess.
arena-create-not-playable = O MyChess não joga este ritmo (menos de 8 minutos de duração estimada). Os outros poderão jogar; você só acompanhará.
arena-create-rated = Valendo rating
arena-create-variant = Variante
arena-create-variant-standard = Padrão
arena-create-variant-chess960 = Xadrez960
arena-create-berserkable = Berserk permitido
arena-create-berserk-off = O incremento passa do dobro do relógio: o Lichess mantém o berserk desligado.
arena-create-streakable = Sequências valem 4 pontos
arena-create-chat = Bate-papo
arena-create-description = Descrição
arena-create-password = Senha (torna o torneio privado)
arena-create-password-note = Compartilhe a senha em separado do link.
arena-create-advanced = Condições de entrada
arena-create-min-rating = Rating mínimo
arena-create-max-rating = Rating máximo
arena-create-min-rated-games = Partidas valendo rating mínimas
arena-create-account-age = Idade mínima da conta
arena-create-age-value = { $days } dias
arena-create-games-value = { $games } partidas
arena-create-any = Qualquer
arena-create-allow-list = Jogadores permitidos
arena-create-allow-hint = Um nome por linha; em branco, todos entram.
arena-create-join = Entrar no torneio ao criar
arena-create-button = Criar torneio
arena-create-working = Criando...
arena-create-save = Salvar
arena-create-saving = Salvando...
arena-create-locked = O Lichess não permite esta mudança agora.
arena-create-needs-connection = Conecte-se ao Lichess para criar um torneio.
arena-create-needs-scope = Este token não cria torneios. Use antes "Autorizar torneios...".
arena-create-rate-limited = Você atingiu o limite de torneios criados hoje; tente de novo em { $hours } h.
arena-edit-button = Editar torneio

# Problemas do formulário
arena-issue-name-length = O nome precisa ter de 2 a 30 caracteres.
arena-issue-name-lichess = O nome não pode conter "lichess".
arena-issue-clock-zero = Defina um tempo ou um incremento.
arena-issue-duration-short = Curta demais para este relógio: aumente a duração ou diminua o relógio.
arena-issue-duration-long = Longa demais para este relógio: diminua a duração ou aumente o relógio.
arena-issue-rated-clock = Este relógio não pode valer rating: escolha um mais lento.
arena-issue-start-past = O início precisa estar no futuro.
arena-issue-start-far = O início está longe demais.
arena-issue-rating-range = O rating mínimo precisa ser menor que o máximo.
arena-issue-allow-name = O jogador permitido { $line } não é um nome de usuário.
arena-issue-description-long = A descrição está longa demais (1000 caracteres).
arena-issue-password-long = A senha está longa demais (100 caracteres).
arena-issue-value = Este valor não é permitido.

# "Torneio criado"
arena-created-title = Torneio criado
arena-created-starts = Começa às { $time } UTC.
arena-created-open = Abrir no painel
arena-created-close = Fechar
