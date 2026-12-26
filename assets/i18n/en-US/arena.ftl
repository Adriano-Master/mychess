# Lichess Arena tournaments (spec m8-13). No equivalent in the Scid: the
# tournament of the Scid is between engines (see tournament.ftl).
# Phase b holds the texts of the state machine; the window of phase c adds
# its own.

menu-online-arena = Arena tournament...
menu-online-arena-create = Create an Arena tournament...
menu-online-arena-leave = Pause or leave the tournament

# What the user is doing
arena-state-none = No tournament
arena-state-loading = Loading...
arena-state-viewing = Not joined
arena-state-joining = Joining...
arena-state-registered = Joined
arena-state-waiting = Waiting for a pairing...
arena-state-playing = Playing a tournament game
arena-state-paused = Paused
arena-state-ended = Tournament over

# Refusals
arena-refused-bad-ref = That is not a tournament link or id.
arena-refused-swiss = Swiss tournaments are not supported yet.
arena-refused-game-link = That is a game; use "Watch a game".
arena-refused-no-arena = No tournament is open.
arena-refused-time-control = MyChess does not play this time control; you can only follow this tournament.
arena-refused-variant = MyChess does not play this variant; you can only follow this tournament.
arena-refused-team-battle = Team battles are not supported.
arena-refused-finished = This tournament is over.
arena-refused-scope-missing = This token cannot join tournaments. Use "Authorize tournaments..." to allow it.
arena-refused-game-in-progress = Finish the game first.
arena-refused-events-not-ready = Not connected to Lichess yet; the next game would not arrive.
arena-refused-too-many-joins = Too many attempts in a row; wait a moment.
arena-refused-form = Check the fields marked in the form.
arena-refused-wrong-state = That cannot be done now.

# Notices
arena-notice-joined = You are in the tournament.
arena-notice-paused = You are paused; your points are kept.
arena-notice-left = You left the tournament.
arena-notice-pause-not-over = Your pause is not over yet.
arena-notice-wrong-entry-code = Wrong password or entry code.
arena-notice-restrictions = You do not meet the entry conditions of this tournament.
arena-notice-not-allowed = Lichess does not let this account join arenas.
arena-notice-too-many-joins = You are joining too many tournaments at once.
arena-notice-withdrawn-no-move = You were taken out of the tournament for not playing. Press Resume.
arena-notice-paused-unplayable = The organizer changed the clock to one MyChess does not play: you were paused.
arena-notice-pairing-stuck = Cannot register for a pairing; check the connection.
arena-notice-created = Tournament created.
arena-notice-create-uncertain = The answer did not arrive. Check at lichess.org whether the tournament exists before trying again.
arena-notice-saved = Tournament saved.
arena-notice-terminated = Tournament terminated.
arena-notice-not-the-creator = Only the player who created the tournament can do that.
arena-notice-forbidden = Lichess does not let this account join tournaments.
arena-notice-not-found = Tournament not found.

# Window of the tournament (phase c)
pane-arena = Lichess tournament
arena-empty = No tournament. Open one from the Online menu.
arena-tab-info = Tournament
arena-tab-standing = Standings
arena-tab-games = Games

arena-open-title = Open a tournament
arena-open-field = Tournament link or id
arena-open-button = View tournament

arena-state-created = Starts in { $time }
arena-state-started = In progress, { $time } left
arena-state-finished = Finished

arena-pace-not-playable = MyChess cannot play this pace (under 8 minutes of estimated duration). You can follow it, but not join. Playable paces: 8+0, 10+0, 6+3, 5+5, 15+10...
arena-variant-unsupported = This variant is not supported: follow only.
arena-team-battle-unsupported = Team battles are not supported: follow only.

arena-join = Join
arena-pause = Pause
arena-resume = Resume
arena-leave = Leave tournament
arena-forget = Stop following
arena-refresh = Refresh
arena-updated-ago = Updated { $secs } s ago
arena-stale = No update for { $secs } s.
arena-copy-link = Copy link
arena-terminate = End tournament
arena-terminate-confirm = This ends the tournament for every player.
arena-quit-confirm = A tournament game is on. Closing MyChess does not end it: your clock keeps running at Lichess.
arena-quit-warning = In a tournament, losing on time counts as a defeat.
arena-confirm-title = Confirm
arena-confirm-yes = Yes
arena-confirm-no = No

arena-password-title = Password or entry code
arena-password-hint = If the organizer gave you a password or code, type it. Leave it blank otherwise.
arena-password-field = Password or code

arena-waiting = Waiting for pairing... { $time }
arena-waiting-others = Waiting for other players.
arena-pairings-closed = Pairings are closed; the tournament ends in { $time }.
arena-first-move = Make your first move in { $secs } s or you leave the tournament.
arena-paused = You are paused; your points are kept.
arena-registered = You are in. Pairings start with the tournament.
arena-playing = You are playing a tournament game.
arena-berserk = Berserk
arena-berserk-tip = Halve your time to earn an extra point if you win
arena-your-rank = Your rank: #{ $rank } of { $total }, { $score } points

arena-info-by = By { $name }
arena-info-clock = { $clock }, { $minutes } min, { $players } players
arena-info-variant = Variant: { $variant }
arena-info-rated = Rated
arena-info-casual = Casual
arena-info-berserk = Berserk allowed
arena-info-private = Needs a password or code
arena-conditions = Entry conditions
arena-condition-line = "{ $condition }": { $verdict }
arena-reauth = This token cannot join or create tournaments.
arena-reauth-button = Authorize tournaments...
arena-scope-checkbox = Also allow joining and creating Arena tournaments
arena-scope-help = Lets MyChess join tournaments and create them on your behalf. It cannot play moves.

arena-col-rank = #
arena-col-player = Player
arena-col-rating = Rating
arena-col-score = Points
arena-streak = streak
arena-row-paused = paused
arena-page-label = Page { $page } of { $total }
arena-page-prev = Previous
arena-page-next = Next
arena-page-mine = My page
arena-standing-limit = Only the first 50 players can be browsed here.
arena-games-note = Lichess only lists the games of the top players.
arena-featured = Featured game
arena-duel-line = { $white } ({ $white_rating }) x { $black } ({ $black_rating })
arena-watch = Watch
arena-final-title = Final result
arena-final-you = You finished #{ $rank } with { $score } points (performance { $perf }).
arena-final-incomplete = Some rows of the result are missing.

arena-bar-tournament = { $name }, #{ $rank }
arena-bar-tournament-nopos = { $name }
arena-reauth-help = Copies the link that creates a token with the tournament scope. Sign out, create the token and connect again.

# Creating and editing a tournament (phase d)
arena-create-title = Create an Arena tournament
arena-edit-title = Edit the tournament
arena-create-name = Name
arena-create-name-hint = Blank: Lichess picks a name
arena-create-clock = Time per player
arena-create-increment = Increment
arena-create-preset = Presets
arena-create-minutes = Duration
arena-create-minutes-value = { $minutes } min
arena-clock-none = No clock
arena-clock-secs = { $secs } s
arena-clock-mins = { $mins } min
arena-increment-value = { $secs } s
arena-create-start = Start
arena-create-start-in = In a few minutes
arena-create-start-at = At a date and time (UTC)
arena-create-start-field = YYYY-MM-DD HH:MM
arena-create-preview = Starts at { $start } UTC; ends at { $end } UTC. Each player can play about { $games } games.
arena-create-preview-approx = The times come from the clock of this computer and are approximate: the server uses its own.
arena-create-playable = You will be able to play this tournament in MyChess.
arena-create-not-playable = MyChess does not play this pace (under 8 minutes of estimated duration). Others will be able to play; you will only follow it.
arena-create-rated = Rated
arena-create-variant = Variant
arena-create-variant-standard = Standard
arena-create-variant-chess960 = Chess960
arena-create-berserkable = Berserk allowed
arena-create-berserk-off = The increment is more than twice the clock: Lichess keeps berserk off.
arena-create-streakable = Streaks are worth 4 points
arena-create-chat = Chat
arena-create-description = Description
arena-create-password = Password (makes the tournament private)
arena-create-password-note = Share the password apart from the link.
arena-create-advanced = Entry conditions
arena-create-min-rating = Minimum rating
arena-create-max-rating = Maximum rating
arena-create-min-rated-games = Minimum rated games
arena-create-account-age = Minimum age of the account
arena-create-age-value = { $days } days
arena-create-games-value = { $games } games
arena-create-any = Any
arena-create-allow-list = Allowed players
arena-create-allow-hint = One name per line; blank lets everybody in.
arena-create-join = Join the tournament when it is created
arena-create-button = Create tournament
arena-create-working = Creating...
arena-create-save = Save
arena-create-saving = Saving...
arena-create-locked = Lichess does not allow this change now.
arena-create-needs-connection = Connect to Lichess to create a tournament.
arena-create-needs-scope = This token cannot create tournaments. Use "Authorize tournaments..." first.
arena-create-rate-limited = You reached the limit of tournaments created today; try again in { $hours } h.
arena-edit-button = Edit tournament

# Problems of the form
arena-issue-name-length = The name must have 2 to 30 characters.
arena-issue-name-lichess = The name cannot contain "lichess".
arena-issue-clock-zero = Set a time or an increment.
arena-issue-duration-short = Too short for this clock: raise the duration or lower the clock.
arena-issue-duration-long = Too long for this clock: lower the duration or raise the clock.
arena-issue-rated-clock = This clock cannot be rated: choose a slower one.
arena-issue-start-past = The start must be in the future.
arena-issue-start-far = The start is too far ahead.
arena-issue-rating-range = The minimum rating must be below the maximum.
arena-issue-allow-name = Allowed player { $line } is not a user name.
arena-issue-description-long = The description is too long (1000 characters).
arena-issue-password-long = The password is too long (100 characters).
arena-issue-value = That value is not allowed.

# "Tournament created"
arena-created-title = Tournament created
arena-created-starts = Starts at { $time } UTC.
arena-created-open = Open in the panel
arena-created-close = Close
