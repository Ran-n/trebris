/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/26 19:44:38.338590
+ Revised: 	2026/12/27 02:08:22.944689
*/

//! Every text, with its languages side by side. `{0}` and `{1}` are filled in by [`fill`].

/// Puts `values` in the places `{0}`, `{1}`… of a text.
#[must_use]
pub fn fill(text: &str, values: &[&str]) -> String {
    let put = |text: String, (at, value): (usize, &&str)| text.replace(&format!("{{{at}}}"), value);
    values.iter().enumerate().fold(text.to_owned(), put)
}

macro_rules! texts {
    ($($name:ident: $en:literal, $gl:literal;)*) => {
        /// The texts of one language.
        #[derive(Debug)]
        #[expect(missing_docs, reason = "each text says what it is")]
        pub struct Texts {
            $(pub $name: &'static str,)*
        }
        pub(crate) static EN: Texts = Texts { $($name: $en,)* };
        pub(crate) static GL: Texts = Texts { $($name: $gl,)* };

        #[cfg(test)]
        const ALL: &[(&str, &str, &str)] = &[$((stringify!($name), $en, $gl),)*];
    };
}

texts! {
    // around everything
    overview: "Overview", "Resumo";
    money: "Money", "Cartos";
    owned: "Owned", "O que tes";
    analysis: "Analysis", "Análise";
    you: "You", "Ti";
    add: "Add", "Engadir";
    back: "Back", "Volver";
    close: "Close", "Pechar";
    save: "Save", "Gardar";
    cancel: "Cancel", "Cancelar";
    delete: "Delete", "Borrar";
    change: "Change", "Cambiar";
    create: "Create", "Crear";
    name: "Name", "Nome";
    note: "Note", "Nota";
    optional: "Optional", "Opcional";
    light_or_dark: "Light or dark", "Claro ou escuro";
    hide_amounts: "Hide or show amounts", "Agochar ou amosar as cantidades";
    not_saved: "Your last change isn't saved on this device yet. Keep the app open.", "O último cambio aínda non está gardado neste aparello. Non peches a aplicación.";
    today: "Today", "Hoxe";
    yesterday: "Yesterday", "Onte";
    nothing_yet: "Nothing yet.", "Aínda nada.";
    total: "Total", "Total";

    // opening
    opening: "Opening…", "Abrindo…";
    in_use: "Trebris is already open", "Trebris xa está aberto";
    in_use_why: "Another window or tab has your ledger. Close it, then try again.", "Outra xanela ou lapela ten as túas contas. Péchaa e volve probar.";
    no_key: "The key to your ledger is missing", "Falta a chave das túas contas";
    no_key_why: "Your ledger is on this device, but the system no longer has the key that opens it. Nothing was changed. You can go on from a backup file.", "As túas contas están neste aparello, pero o sistema xa non ten a chave que as abre. Non se cambiou nada. Podes seguir cunha copia de seguranza.";
    newer: "This ledger needs a newer Trebris", "Estas contas precisan un Trebris máis novo";
    newer_why: "A later version wrote part of it. Update the app to open it.", "Unha versión posterior escribiu unha parte. Actualiza a aplicación para abrilas.";
    failed: "Your ledger can't be opened", "Non se poden abrir as túas contas";
    failed_why: "Nothing was changed. Close the app and try again.", "Non se cambiou nada. Pecha a aplicación e volve probar.";
    cut_off: "The end of your ledger was damaged. The last change may be missing: check it. A copy of the whole file was kept.", "O final das túas contas estaba danado. Pode faltar o último cambio: revísao. Gardouse unha copia do ficheiro enteiro.";
    restore_failed: "The backup couldn't be written on this device. Nothing was changed.", "Non se puido escribir a copia neste aparello. Non se cambiou nada.";
    try_again: "Try again", "Volver probar";

    // the first time
    welcome: "What everything you own is worth", "Canto vale todo o que tes";
    welcome_why: "Write down what you have today. It stays on this device, encrypted, and you can change it later.", "Anota o que tes hoxe. Queda neste aparello, cifrado, e podes cambialo despois.";
    main_currency: "Main currency", "Moeda principal";
    your_accounts: "Your accounts", "As túas contas";
    how_much_now: "In it now", "Hai agora";
    another_account: "Another account", "Outra conta";
    start: "Start", "Comezar";
    have_backup: "I have a backup file", "Teño unha copia de seguranza";
    current_account: "Current account", "Conta corrente";
    savings: "Savings", "Aforros";
    wallet: "Wallet", "Carteira";
    things: "My things", "As miñas cousas";
    broker: "Broker", "Broker";
    crypto_wallet: "Crypto wallet", "Carteira de cripto";
    credit_card: "Credit card", "Tarxeta de crédito";
    loan: "Loan", "Préstamo";

    // overview
    worth_line: "Everything you own, minus what you owe", "Todo o que tes, menos o que debes";
    this_year: "this year", "este ano";
    one_year: "1 year", "1 ano";
    three_years: "3 years", "3 anos";
    all: "All", "Todo";
    period: "Period", "Período";
    what_changed: "What changed your worth this year", "Que cambiou o teu patrimonio este ano";
    where_it_is: "Where it is", "Onde está";
    after_loans: "with loans taken off", "descontados os préstamos";
    in_and_out: "Money in and out", "Cartos que entran e saen";
    last_12: "Last 12 months", "Últimos 12 meses";
    came_in: "Came in", "Entrou";
    went_out: "Went out", "Saíu";
    kept: "Kept", "Quedou";
    worth_knowing: "Worth knowing", "Convén sabelo";
    coming_up: "Coming up", "O que vén";
    late: "late, {0}", "con atraso, {0}";
    mark_done: "It is paid", "Xa está pago";
    stop_repeating: "Stop repeating", "Que non se repita máis";
    nothing_coming: "Rent, salary or subscriptions that repeat show here.", "Aquí aparecen o alugueiro, o salario ou as subscricións que se repiten.";
    step_start: "Start", "Comezo";
    step_saved: "Saved", "Aforro";
    step_loan: "Loan paid", "Débeda";
    step_property: "Property", "Vivendas";
    step_markets: "Markets", "Mercados";
    step_vehicles: "Vehicles", "Vehículos";
    step_other: "Other", "Outros";
    step_written: "New here", "Novo aquí";

    // groups of things
    property: "Property", "Vivendas";
    shares: "Shares and funds", "Accións e fondos";
    vehicles: "Vehicles", "Vehículos";
    metals: "Metals", "Metais";
    crypto: "Crypto", "Cripto";
    cards: "Cards", "Cartas";
    other: "Other", "Outros";

    // facts
    fact_property: "is in property, which is slow to sell", "está en vivendas, que tardan en venderse";
    fact_runway: "months you could live on your money", "meses que poderías vivir dos teus cartos";
    fact_kept: "of what came in this year was kept", "do que entrou este ano quedou contigo";
    fact_fall: "of your worth is property. If prices fell 10 %, you would lose {0}.", "do teu patrimonio son vivendas. Se os prezos baixasen un 10 %, perderías {0}.";
    fact_gain: "is what your investments gained on what you paid for them.", "é o que gañaron os teus investimentos sobre o que pagaches.";
    fact_covered: "months of usual spending are covered by your money.", "meses de gasto habitual están cubertos polos teus cartos.";
    fact_top: "of this year's spending goes on {0}.", "do gasto deste ano vai para {0}.";

    // money
    summary: "Summary", "Resumo";
    history: "History", "Historial";
    categories: "Categories", "Categorías";
    tags: "Tags", "Etiquetas";
    your_money: "Your money", "Os teus cartos";
    in_accounts: "in {0} accounts", "en {0} contas";
    in_account: "in 1 account", "nunha conta";
    came_in_month: "Came in, {0}", "Entrou, {0}";
    went_out_month: "Went out, {0}", "Saíu, {0}";
    against_usual: "{0} against a usual month", "{0} sobre un mes habitual";
    first_month: "your first month here", "o teu primeiro mes aquí";
    move_money: "Move money", "Mover cartos";
    new_account: "New account", "Conta nova";
    where_went: "Where {0}'s money went", "A onde foron os cartos de {0}";
    month_against: "{0} against a usual month", "{0} fronte a un mes habitual";
    choose_category: "Choose a category to look inside", "Escolle unha categoría para ver dentro";
    a_usual_month: "A usual month (the line)", "Un mes habitual (a liña)";
    latest: "Latest", "O último";
    see_everything: "See everything", "Velo todo";
    how_much_kept: "How much you keep", "Canto che queda";
    how_much_kept_why: "Part of what came in that you didn't spend. The dashed line is the 12-month average, {0}", "Parte do que entrou que non gastaches. A liña descontinua é a media de 12 meses, {0}";
    from_savings: "From before", "Do que había";
    search: "Search a name, category or tag", "Buscar un nome, categoría ou etiqueta";
    all_accounts: "Accounts", "Contas";
    all_categories: "Categories", "Categorías";
    all_tags: "Tags", "Etiquetas";
    movements: "{0} movements", "{0} movementos";
    movement: "1 movement", "1 movemento";
    spent: "Spent", "Gastado";
    received: "Received", "Recibido";
    nothing_matches: "Nothing matches. Clear a filter or change the search.", "Nada coincide. Quita un filtro ou cambia a busca.";
    show_more: "Show more", "Ver máis";
    spending_year: "Spending, last 12 months", "Gasto dos últimos 12 meses";
    in_all: "{0} in all. Choose one to look inside", "{0} en total. Escolle unha para ver dentro";
    new_category: "New category", "Categoría nova";
    new_subcategory: "New subcategory", "Subcategoría nova";
    a_month: "{0} a month", "{0} ao mes";
    inside: "Inside {0}", "Dentro de {0}";
    not_sorted: "Not sorted further", "Sen subcategoría";
    latest_in: "Latest in {0}", "O último en {0}";
    tag: "Tag", "Etiqueta";
    account: "Account", "Conta";
    new_tag: "New tag", "Etiqueta nova";
    cost_you: "{0} cost you", "{0} custouche";
    payments: "Payments", "Pagamentos";
    days_spending: "Days with spending", "Días con gasto";
    biggest: "Biggest", "O maior";
    day_by_day: "Day by day", "Día a día";
    month_by_month: "Month by month", "Mes a mes";
    went_on: "What it went on", "En que se foi";
    every_payment: "Every payment", "Todos os pagamentos";
    tag_empty: "Add this tag to a payment and it shows here.", "Pon esta etiqueta nun pagamento e aparecerá aquí.";
    tags_empty: "A tag puts together what belongs together, whatever its category: a trip, a party, the car.", "Unha etiqueta xunta o que vai xunto, sexa da categoría que sexa: unha viaxe, unha festa, o coche.";
    moved_to: "{0} to {1}", "De {0} a {1}";
    opening_balance: "What was there", "O que había";
    corrected: "Corrected balance", "Saldo corrixido";
    sold: "Sold", "Vendido";
    set_balance: "Correct the balance", "Corrixir o saldo";
    set_balance_why: "The difference is noted apart. It counts neither as spending nor as income.", "A diferenza anótase á parte. Non conta como gasto nin como ingreso.";
    put_away: "Put away", "Arquivar";
    bring_back: "Bring back", "Recuperar";
    kind: "Kind", "Tipo";

    // adding
    tab_spent: "Spent", "Gastei";
    tab_received: "Received", "Recibín";
    tab_moved: "Moved", "Movín";
    tab_bought: "Bought", "Merquei";
    amount: "Amount", "Cantidade";
    category: "Category", "Categoría";
    new: "New", "Nova";
    what_it_is: "What it is", "Que é";
    paid_from: "Paid from", "Pagado desde";
    into: "Into", "Entra en";
    from: "From", "Desde";
    to: "To", "A";
    swap: "Swap", "Inverter";
    when: "When", "Cando";
    repeats: "Repeats", "Repítese";
    never: "No", "Non";
    each_week: "Every week", "Cada semana";
    each_month: "Every month", "Cada mes";
    each_year: "Every year", "Cada ano";
    move_why: "Moving money between your accounts is not spending, so it doesn't change your statistics.", "Mover cartos entre as túas contas non é gastar, así que non cambia as túas estatísticas.";
    save_another: "Save and add another", "Gardar e engadir outro";
    another: "Add another", "Engadir outro";
    need_amount: "Type an amount above zero.", "Escribe unha cantidade maior ca cero.";
    need_category: "Choose a category.", "Escolle unha categoría.";
    need_account_line: "Write down at least one account.", "Anota polo menos unha conta.";
    need_account: "Choose an account.", "Escolle unha conta.";
    need_less: "That is more than there is.", "Iso é máis do que hai.";
    need_smaller: "That figure is too large.", "Esa cantidade é grande de máis.";
    need_end: "Check the last payment's date.", "Revisa a data do último pago.";
    need_two: "Choose two different accounts.", "Escolle dúas contas distintas.";
    need_name: "Give it a name.", "Ponlle un nome.";
    need_date: "That date doesn't exist.", "Esa data non existe.";
    need_other_name: "That name is taken.", "Ese nome xa está collido.";
    need_fewer_decimals: "Too many decimals.", "Demasiados decimais.";
    still_used: "Something still uses it.", "Aínda hai algo que o usa.";
    refused: "That can't be saved like this.", "Así non se pode gardar.";
    added_to: "Added {0} to {1}", "Engadido: {0} en {1}";
    moved_done: "Moved {0} to {1}", "Movido: {0} a {1}";
    saved: "Saved", "Gardado";
    deleted: "Deleted", "Borrado";
    undo: "Undo", "Desfacer";
    change_movement: "Change", "Cambiar";
    what_bought: "What you bought", "Que mercaches";
    one_share: "Shares", "Accións";
    one_crypto: "Crypto", "Cripto";
    one_metal: "Metal", "Metal";
    one_card: "Card", "Carta";
    one_property: "Property", "Vivenda";
    one_vehicle: "Vehicle", "Vehículo";
    one_other: "Other", "Outra";
    how_many: "How many", "Cantas";
    whole_price: "What it cost", "Canto custou";
    had_it: "I already had it", "Xa o tiña";
    worth_now: "Worth now", "Vale agora";
    metal: "Metal", "Metal";
    gold: "Gold", "Ouro";
    silver: "Silver", "Prata";
    platinum: "Platinum", "Platino";
    palladium: "Palladium", "Paladio";
    copper: "Copper", "Cobre";
    weight: "Weight in grams", "Peso en gramos";
    purity: "Purity", "Pureza";
    certified: "Certified", "Certificado";
    raw: "Raw", "En bruto";
    gram_price: "Price of a gram", "Prezo do gramo";
    more_of: "More of something you have?", "Máis de algo que tes?";
    no_new: "No, something new", "Non, algo novo";

    // owned
    what_you_own: "What you own", "O que tes";
    everything_owned: "Everything you own", "Todo o que tes";
    before_loans: "before loans", "sen descontar préstamos";
    you_owe: "You owe", "Debes";
    investments: "Investments", "Investimentos";
    on_paid: "{0} on what you paid", "{0} sobre o que pagaches";
    loans: "{0} loans", "{0} préstamos";
    one_loan: "1 loan", "1 préstamo";
    no_loans: "no loans", "sen préstamos";
    invest_title: "Your investments against what you paid", "Os teus investimentos fronte ao que pagaches";
    invest_why: "Shares, crypto and metals", "Accións, cripto e metais";
    worth: "Worth", "Valor";
    paid_in: "Paid in", "Pagado";
    how_fast: "How fast you could use it", "Canto tardarías en usalo";
    fast_today: "Today, as money", "Hoxe, en cartos";
    fast_days: "Within days", "En días";
    fast_weeks: "Within weeks", "En semanas";
    fast_months: "Months or more", "En meses ou máis";
    everything: "Everything", "Todo";
    last_2_years: "Last 2 years", "Últimos 2 anos";
    price: "Price", "Prezo";
    paid: "Paid", "Pagado";
    gain: "Gain", "Ganancia";
    part_of_all: "Part of all", "Parte do total";
    by_hand: "by hand", "á man";
    owned_empty: "Add your home, your car, shares, gold or a valuable card.", "Engade a túa casa, o coche, accións, ouro ou unha carta de valor.";
    since: "since {0}", "desde {0}";
    owed: "Owed", "Débeda";
    yours: "Yours", "Teu";
    yours_dial: "yours", "teu";
    yours_grows: "The part that is yours", "A parte que é túa";
    yours_grows_why: "The shaded space between what it is worth and what you owe", "O espazo sombreado entre o que vale e o que debes";
    each_year_pays: "What each year's payments do", "Que fan os pagos de cada ano";
    each_year_pays_why: "Until {0}; paler years are still to come", "Ata {0}; os anos máis claros aínda están por vir";
    pays_off: "Pays off the loan", "Amortiza";
    interest: "Interest", "Xuros";
    if_more: "If you paid {0} more a month", "Se pagases {0} máis ao mes";
    years_count: "{0} years", "{0} anos";
    sooner: "sooner without a loan", "antes sen préstamo";
    less_interest: "less interest", "menos en xuros";
    paid_so_far: "Paid so far", "Pagado ata agora";
    loan_paid_off: "Loan paid off", "Préstamo amortizado";
    cost_borrowing: "the cost of borrowing", "o custo de pedir prestado";
    value_over_time: "Its value", "O seu valor";
    set_price: "Set today's value", "Poñer o valor de hoxe";
    price_each: "What one is worth", "Canto vale unha";
    drift: "Change a year, in percent", "Cambio ao ano, en tanto por cento";
    drift_why: "Moves the value between the prices you type. −9 suits many cars.", "Move o valor entre os prezos que escribes. −9 acáelle a moitos coches.";
    sell: "Sell", "Vender";
    sold_for: "What you got", "Canto recibiches";
    add_loan: "Add its loan", "Engadir o seu préstamo";
    owed_now: "What you owe now", "Canto debes agora";
    yearly_rate: "Yearly interest, in percent", "Xuro anual, en tanto por cento";
    ends: "Last payment", "Último pago";
    payment_day: "Day of the month it is paid", "Día do mes no que se paga";
    all_paid: "Paid in all", "Pagado en total";
    of_it_interest: "Interest in it", "Xuros incluídos";
    write_payment: "Write this month's payment", "Anotar o pago deste mes";
    loan_payment: "Loan payment", "Pago do préstamo";
    delete_thing: "Delete with its history", "Borrar co seu historial";
    delete_sure: "This deletes {0} and {1}. The rest stays.", "Isto borra {0} e {1}. O demais queda.";

    // analysis
    reach: "At this pace you reach {0} in {1}", "A este ritmo chegas a {0} en {1}";
    reach_never: "At this pace you don't reach {0}", "A este ritmo non chegas a {0}";
    reach_done: "You reached {0}", "Chegaches a {0}";
    reach_why: "Keeping {0} a month. The line grows 2.5 % a year; the band goes from 0 to 5 %", "Quedando con {0} ao mes. A liña medra un 2,5 % ao ano; a banda vai do 0 ao 5 %";
    expected: "Expected", "Previsto";
    goals: "Goals", "Metas";
    goal: "Goal {0}", "Meta {0}";
    goal_done: "done", "feita";
    new_goal: "New goal", "Meta nova";
    goal_worth: "Be worth", "Ter un patrimonio de";
    goal_saved: "Have in an account", "Ter nunha conta";
    goal_monthly: "Keep each month", "Quedar cada mes con";
    goal_runway: "Months of spending set aside", "Meses de gasto apartados";
    goal_own: "Own part of something, in percent", "Ter parte de algo, en tanto por cento";
    target: "How much", "Canto";
    change_by_month: "How your worth changed each month", "Como cambiou o teu patrimonio cada mes";
    in_percent: "In percent", "En tanto por cento";
    grew: "grew", "medrou";
    shrank: "shrank", "minguou";
    year: "Year", "Ano";
    too_early: "This fills in as months go by.", "Isto énchese co paso dos meses.";

    // settings
    settings: "Settings", "Axustes";
    language: "Language", "Lingua";
    theme: "Theme", "Tema";
    theme_system: "As the system", "Coma o sistema";
    theme_light: "Light", "Claro";
    theme_dark: "Dark", "Escuro";
    number_marks: "Numbers", "Números";
    your_data: "Your data", "Os teus datos";
    backup: "Backup file", "Copia de seguranza";
    backup_why: "Encrypted. Only its recovery code opens it, so keep both, apart.", "Cifrada. Só a abre o seu código de recuperación, así que garda os dous, por separado.";
    backup_make: "Save a backup", "Gardar unha copia";
    backup_open: "Open a backup", "Abrir unha copia";
    backup_saved: "Saved: {0}", "Gardada: {0}";
    backup_failed: "The file could not be saved.", "Non se puido gardar o ficheiro.";
    code_title: "Write this code down", "Anota este código";
    code_why: "Only this code opens the file. We don't have it, so we can't give it back to you.", "Só este código abre o ficheiro. Nós non o temos, así que non cho podemos devolver.";
    copy: "Copy", "Copiar";
    copied: "Copied", "Copiado";
    code_kept: "I have saved it", "Xa o gardei";
    choose_file: "Choose the file", "Escolle o ficheiro";
    file_chosen: "File chosen", "Ficheiro escollido";
    code: "Recovery code", "Código de recuperación";
    code_wrong: "That code doesn't open this file.", "Ese código non abre este ficheiro.";
    code_typo: "There is a mistake in the code.", "Hai un erro no código.";
    file_wrong: "That isn't a Trebris backup.", "Iso non é unha copia de Trebris.";
    restored: "Your backup is open", "A túa copia está aberta";
    never_saved: "Never saved", "Nunca gardada";
    about: "About Trebris", "Sobre Trebris";
    about_name: "Trebris is a made-up word from two Celtic roots: *trebā, home and all that belongs to it, and *brīgo-, power; in Old Irish, also worth.", "Trebris é unha palabra inventada con dúas raíces celtas: *trebā, a casa e todo o que lle pertence, e *brīgo-, poder; en irlandés antigo, tamén valor.";
    about_private: "Everything is on this device, encrypted. Trebris sends none of it anywhere.", "Todo está neste aparello, cifrado. Trebris non envía nada diso a ningures.";
    license: "License", "Licenza";
    source_code: "Source code", "Código fonte";
    version: "Version", "Versión";

    // the categories people start with
    cat_home: "Home and bills", "Casa e recibos";
    cat_electricity: "Electricity", "Luz";
    cat_water: "Water", "Auga";
    cat_internet: "Internet and phone", "Internet e teléfono";
    cat_rent: "Rent", "Alugueiro";
    cat_food: "Food", "Comida";
    cat_supermarket: "Supermarket", "Supermercado";
    cat_restaurants: "Restaurants", "Restaurantes";
    cat_coffee: "Coffee", "Café";
    cat_leisure: "Leisure", "Lecer";
    cat_going_out: "Going out", "Saír";
    cat_subscriptions: "Subscriptions", "Subscricións";
    cat_sport: "Sport", "Deporte";
    cat_holidays: "Holidays", "Vacacións";
    cat_flights: "Flights", "Voos";
    cat_hotels: "Hotels", "Hoteis";
    cat_activities: "Activities", "Actividades";
    cat_transport: "Transport", "Transporte";
    cat_fuel: "Car fuel", "Combustible";
    cat_bus: "Bus and metro", "Bus e metro";
    cat_train: "Train", "Tren";
    cat_parking: "Parking", "Aparcamento";
    cat_health: "Health", "Saúde";
    cat_pharmacy: "Pharmacy", "Farmacia";
    cat_dentist: "Dentist", "Dentista";
    cat_other: "Other", "Outros";
    cat_clothes: "Clothes", "Roupa";
    cat_gifts: "Gifts", "Agasallos";
    cat_fees: "Taxes and fees", "Impostos e comisións";
    cat_salary: "Salary", "Salario";
    cat_rent_in: "Rent received", "Alugueiro cobrado";
    cat_gift_in: "Gift", "Agasallo";
    cat_other_in: "Other income", "Outros ingresos";

    // the updater
    up_title: "Updates", "Actualizacións";
    up_source: "This copy was built from source. Update it with git pull and a new build.", "Esta copia compilouse desde o código. Actualízaa con git pull e compila de novo.";
    up_never: "Not checked yet.", "Aínda non se comprobou.";
    up_checking: "Checking…", "Comprobando…";
    up_latest: "Trebris is up to date (last check: {0}).", "Trebris está ao día (última comprobación: {0}).";
    up_available: "Trebris {0} is available.", "Trebris {0} está dispoñible.";
    up_no_build: "Trebris {0} is out, but has no build for this system yet.", "Saíu Trebris {0}, pero aínda non o hai para este sistema.";
    up_skipped: "Trebris {0} is available; you chose to skip it.", "Trebris {0} está dispoñible; escolliches saltalo.";
    up_failed: "Couldn’t check for updates: {0}.", "Non se puido comprobar se hai actualizacións: {0}.";
    up_automatic: "Check for updates automatically", "Comprobar automaticamente se hai actualizacións";
    up_check: "Check now", "Comprobar agora";
    up_unskip: "Stop skipping {0}", "Deixar de saltar {0}";
    up_update: "Update and restart", "Actualizar e reiniciar";
    up_update_phone: "Update", "Actualizar";
    up_skip: "Skip this version", "Saltar esta versión";
    up_hide: "Hide", "Agochar";
    up_downloading: "Downloading Trebris {0}… {1}", "Descargando Trebris {0}… {1}";
    up_installing: "Installing Trebris {0}…", "Instalando Trebris {0}…";
    up_waits: "Trebris {0} is ready. It starts when you close Trebris.", "Trebris {0} está listo. Empeza cando peches Trebris.";
    up_restart: "Restart now", "Reiniciar agora";
    up_handed: "Android asks you to confirm the update.", "Android pídeche que confirmes a actualización.";
    up_allow: "Allow Trebris to install apps, then press Update again.", "Permite que Trebris instale aplicacións e preme Actualizar outra vez.";
    up_updated: "Updated to Trebris {0}.", "Actualizado a Trebris {0}.";
    up_bad_sum: "The download of Trebris {0} didn’t match its checksum, so it wasn’t installed.", "A descarga de Trebris {0} non coincide coa súa suma de verificación e non se instalou.";
    up_bad_sign: "The download of Trebris {0} isn’t signed with Trebris’s release key, so it wasn’t installed.", "A descarga de Trebris {0} non está asinada coa clave de Trebris e non se instalou.";
    up_no_download: "Trebris {0} couldn’t be downloaded: {1}.", "Non se puido descargar Trebris {0}: {1}.";
    up_no_place: "Trebris {0} couldn’t be installed, and this one stays as it was. You can download it from the release page and install it yourself.", "Non se puido instalar Trebris {0} e este segue como estaba. Podes descargalo da páxina da versión e instalalo ti.";
    up_stopped: "The installer of Trebris {0} stopped before it finished. Its log: {1}", "O instalador de Trebris {0} parou antes de rematar. O seu rexistro: {1}";
    up_page: "Release page", "Páxina da versión";
    up_slow: "it took too long", "tardou de máis";
    up_no_server: "the server couldn’t be found", "non se atopou o servidor";
    up_no_connection: "the connection failed", "fallou a conexión";
    up_senseless: "the answer made no sense", "a resposta non ten sentido";
    up_not_secure: "the connection isn’t secure", "a conexión non é segura";
    up_answered: "the server answered {0}", "o servidor respondeu {0}";
    up_disk: "the file couldn’t be saved", "non se puido gardar o ficheiro";
    no_web_view: "Trebris needs Microsoft Edge WebView2, and this computer doesn’t have it. Press OK to get it from Microsoft (choose the Evergreen Bootstrapper), then open Trebris again.", "Trebris precisa Microsoft Edge WebView2 e este ordenador non o ten. Preme Aceptar para obtelo na páxina de Microsoft (escolle o Evergreen Bootstrapper) e abre Trebris outra vez.";
    made_by: "Made by Ran#", "Feito por Ran#";
    from_source: "built from source", "compilado desde o código";
    releases: "Releases", "Versións";
    changelog: "What changed", "Que cambiou";
    report: "Report a problem", "Informar dun problema";
    third_party: "Third-party licences", "Licenzas de terceiros";
    file_saved: "Saved: {0}", "Gardouse: {0}";
}

#[cfg(test)]
mod tests {
    use super::{ALL, fill};

    #[test]
    fn values_go_in_their_places() {
        assert_eq!(fill("{0} to {1}", &["Bank", "Wallet"]), "Bank to Wallet");
        assert_eq!(fill("De {1} a {0}, {0}", &["a", "b"]), "De b a a, a");
    }

    #[test]
    fn both_languages_have_every_text_with_the_same_places() {
        for (name, en, gl) in ALL {
            assert!(!en.is_empty() && !gl.is_empty(), "{name}");
            for place in ["{0}", "{1}"] {
                assert_eq!(en.contains(place), gl.contains(place), "{name} {place}");
            }
        }
    }
}
