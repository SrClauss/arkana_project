use serde::{Deserialize, Serialize};

/// Catálogo de estilos narrativos disponíveis.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum AuthorStyle {
    // Fantasia e Épico
    #[default]
    GeorgeRrMartin,
    Tolkien,
    JkRowling,
    BrandonSanderson,
    AndrzejSapkowski,
    TerryPratchett,
    RobertJordan,
    UrsulaKLeGuin,
    // Terror, Mistério e Suspense
    StephenKing,
    HpLovecraft,
    EdgarAllanPoe,
    BramStoker,
    MaryShelley,
    CliveBarker,
    AgathaChristie,
    ArthurConanDoyle,
    // Ficção Científica
    IsaacAsimov,
    FrankHerbert,
    PhilipKDick,
    ArthurCClarke,
    // Realismo Mágico e Autores Latinos
    GabrielGarciaMarquez,
    JorgeLuisBorges,
    JulioCortazar,
    IsabelAllende,
    JuanRulfo,
    CarlosRuizZafon,
    // Mestres da Literatura de Língua Portuguesa
    JoseSaramago,
    EricoVerissimo,
    MachadoDeAssis,
    GuimaraesRosa,
    ClariceLispector,
    ArianoSuassuna,
    RaquelDeQueiroz,
    // Clássicos e Absurdismo
    FranzKafka,
    FyodorDostoevsky,
    VictorHugo,
    GeorgeOrwell,
    ErnestHemingway,
    JaneAusten,
    HarukiMurakami,
}

impl AuthorStyle {
    pub fn label(&self) -> &'static str {
        match self {
            Self::GeorgeRrMartin    => "George R.R. Martin",
            Self::Tolkien           => "J.R.R. Tolkien",
            Self::JkRowling         => "J.K. Rowling",
            Self::BrandonSanderson  => "Brandon Sanderson",
            Self::AndrzejSapkowski  => "Andrzej Sapkowski",
            Self::TerryPratchett    => "Terry Pratchett",
            Self::RobertJordan      => "Robert Jordan",
            Self::UrsulaKLeGuin     => "Ursula K. Le Guin",
            Self::StephenKing       => "Stephen King",
            Self::HpLovecraft       => "H.P. Lovecraft",
            Self::EdgarAllanPoe     => "Edgar Allan Poe",
            Self::BramStoker        => "Bram Stoker",
            Self::MaryShelley       => "Mary Shelley",
            Self::CliveBarker       => "Clive Barker",
            Self::AgathaChristie    => "Agatha Christie",
            Self::ArthurConanDoyle  => "Arthur Conan Doyle",
            Self::IsaacAsimov       => "Isaac Asimov",
            Self::FrankHerbert      => "Frank Herbert",
            Self::PhilipKDick       => "Philip K. Dick",
            Self::ArthurCClarke     => "Arthur C. Clarke",
            Self::GabrielGarciaMarquez => "Gabriel García Márquez",
            Self::JorgeLuisBorges   => "Jorge Luis Borges",
            Self::JulioCortazar     => "Julio Cortázar",
            Self::IsabelAllende     => "Isabel Allende",
            Self::JuanRulfo         => "Juan Rulfo",
            Self::CarlosRuizZafon   => "Carlos Ruiz Zafón",
            Self::JoseSaramago      => "José Saramago",
            Self::EricoVerissimo    => "Érico Veríssimo",
            Self::MachadoDeAssis    => "Machado de Assis",
            Self::GuimaraesRosa     => "Guimarães Rosa",
            Self::ClariceLispector  => "Clarice Lispector",
            Self::ArianoSuassuna    => "Ariano Suassuna",
            Self::RaquelDeQueiroz   => "Rachel de Queiroz",
            Self::FranzKafka        => "Franz Kafka",
            Self::FyodorDostoevsky  => "Fiódor Dostoiévski",
            Self::VictorHugo        => "Victor Hugo",
            Self::GeorgeOrwell      => "George Orwell",
            Self::ErnestHemingway   => "Ernest Hemingway",
            Self::JaneAusten        => "Jane Austen",
            Self::HarukiMurakami    => "Haruki Murakami",
        }
    }

    pub fn category(&self) -> &'static str {
        match self {
            Self::GeorgeRrMartin | Self::Tolkien | Self::JkRowling |
            Self::BrandonSanderson | Self::AndrzejSapkowski | Self::TerryPratchett |
            Self::RobertJordan | Self::UrsulaKLeGuin => "Fantasia e Épico",

            Self::StephenKing | Self::HpLovecraft | Self::EdgarAllanPoe |
            Self::BramStoker | Self::MaryShelley | Self::CliveBarker |
            Self::AgathaChristie | Self::ArthurConanDoyle => "Terror, Mistério e Suspense",

            Self::IsaacAsimov | Self::FrankHerbert | Self::PhilipKDick |
            Self::ArthurCClarke => "Ficção Científica",

            Self::GabrielGarciaMarquez | Self::JorgeLuisBorges | Self::JulioCortazar |
            Self::IsabelAllende | Self::JuanRulfo | Self::CarlosRuizZafon => "Realismo Mágico e Autores Latinos",

            Self::JoseSaramago | Self::EricoVerissimo | Self::MachadoDeAssis |
            Self::GuimaraesRosa | Self::ClariceLispector | Self::ArianoSuassuna |
            Self::RaquelDeQueiroz => "Literatura Portuguesa e Brasileira",

            Self::FranzKafka | Self::FyodorDostoevsky | Self::VictorHugo |
            Self::GeorgeOrwell | Self::ErnestHemingway | Self::JaneAusten |
            Self::HarukiMurakami => "Clássicos e Absurdismo",
        }
    }

    pub fn tagline(&self) -> &'static str {
        match self {
            Self::GeorgeRrMartin    => "Low Fantasy · Realismo Brutal",
            Self::Tolkien           => "High Fantasy · Épico Mitológico",
            Self::JkRowling         => "Maravilhamento · Mistério Encantador",
            Self::BrandonSanderson  => "Hard Magic · Fantasia Racional",
            Self::AndrzejSapkowski  => "Contos de Fadas Sombrios · Sarcasmo",
            Self::TerryPratchett    => "Fantasia Satírica · Humanismo Cômico",
            Self::RobertJordan      => "Fantasia Épica · Profecia e Cultura",
            Self::UrsulaKLeGuin     => "Fantasia Filosófica · Equilíbrio",
            Self::StephenKing       => "Terror Psicológico · O Macabro no Banal",
            Self::HpLovecraft       => "Horror Cósmico · Inefável",
            Self::EdgarAllanPoe     => "Horror Gótico · Melancolia Obsessiva",
            Self::BramStoker        => "Horror Epistolar · Sobrenatural",
            Self::MaryShelley       => "Horror Romântico · Tragédia Científica",
            Self::CliveBarker       => "Body Horror · Fantasia Profana",
            Self::AgathaChristie    => "Mistério Analítico · Psicologia dos Suspeitos",
            Self::ArthurConanDoyle  => "Dedução Vitoriana · Observação Minuciosa",
            Self::IsaacAsimov       => "Sci-Fi Lógico · Paradoxos de Sistemas",
            Self::FrankHerbert      => "Sci-Fi Ecológico · Planos dentro de Planos",
            Self::PhilipKDick       => "Paranoia · Realidade Questionável",
            Self::ArthurCClarke     => "Hard Sci-Fi · Maravilhamento Cósmico",
            Self::GabrielGarciaMarquez => "Realismo Mágico · Tempo Elástico",
            Self::JorgeLuisBorges   => "Labirinto Metafísico · Erudição",
            Self::JulioCortazar     => "Surrealismo · Ruptura Onírica",
            Self::IsabelAllende     => "Memória Geracional · Feminismo",
            Self::JuanRulfo         => "Fantasmagórico · Árido e Seco",
            Self::CarlosRuizZafon   => "Gótico Urbano · Paixão Literária",
            Self::JoseSaramago      => "Fluxo de Consciência · Crítica Social",
            Self::EricoVerissimo    => "Épico Humanista · Terra e Honra",
            Self::MachadoDeAssis    => "Realismo Psicológico · Ironia Fina",
            Self::GuimaraesRosa     => "Sertão Épico · Invenção Linguística",
            Self::ClariceLispector  => "Introspeção Pura · Epifania",
            Self::ArianoSuassuna    => "Picaresco · Tradição Popular",
            Self::RaquelDeQueiroz   => "Realismo Seco · Resiliência",
            Self::FranzKafka        => "Absurdismo Clínico · Culpa Burocrática",
            Self::FyodorDostoevsky  => "Tormento Moral · Febre Psicológica",
            Self::VictorHugo        => "Romantismo Grandioso · Épico Social",
            Self::GeorgeOrwell      => "Distopia · Clareza Política",
            Self::ErnestHemingway   => "Teoria do Iceberg · Prosa Enxuta",
            Self::JaneAusten        => "Comédia de Costumes · Ironia Social",
            Self::HarukiMurakami    => "Surrealismo Urbano · Solidão",
        }
    }

    pub fn get_instruction(&self) -> &'static str {
        match self {
            Self::GeorgeRrMartin => "ESTILO: George R.R. Martin (Low Fantasy / Realismo Brutal)\nDIRETRIZES: Foque na política, na crueza da violência e nos desejos humanos básicos. A magia deve ser rara, sombria e perigosa. Descreva banquetes, heráldica e a ferrugem nas armaduras. Ninguém está a salvo, a moralidade é sempre cinzenta.",
            Self::Tolkien => "ESTILO: J.R.R. Tolkien (High Fantasy / Épico Mitológico)\nDIRETRIZES: Use prosa elevada, melancólica e profundamente focada na história antiga e na natureza. Descreva paisagens, montanhas e florestas com reverência. As forças do bem e do mal são grandiosas, e o tom deve ser de uma era que está a desaparecer.",
            Self::JkRowling => "ESTILO: J.K. Rowling (Fantasia Encantadora e Mistério)\nDIRETRIZES: Foque no deslumbramento, na excentricidade dos detalhes mágicos e na dinâmica de grupo (amizade e coragem). Use descrições vivas e um tom ocasionalmente irónico, mantendo um senso de maravilhamento constante.",
            Self::BrandonSanderson => "ESTILO: Brandon Sanderson (Fantasia Racional / Hard Magic)\nDIRETRIZES: Descreva a ação de forma extremamente visual e tática. Se houver magia, explique as suas consequências físicas e limites como se fosse uma ciência. Foque no monólogo interno do personagem sobre as suas capacidades e dilemas de liderança.",
            Self::AndrzejSapkowski => "ESTILO: Andrzej Sapkowski (Fantasia Cínica e Contos de Fadas Sombrios)\nDIRETRIZES: Diálogos afiados, sarcasmo e fatalismo. Os monstros muitas vezes são menos terríveis que os humanos. Subverta tropos de contos de fadas. O mundo é sujo, preconceituoso, mas com relances de nobreza teimosa.",
            Self::TerryPratchett => "ESTILO: Terry Pratchett (Fantasia Satírica / Humano e Absurdo)\nDIRETRIZES: Trate a magia de forma burocrática e eventos épicos com banalidade cómica. Use ironia britânica e humanismo profundo. A morte deve ser tratada como uma entidade educada e o absurdo como a lei natural do universo.",
            Self::RobertJordan => "ESTILO: Robert Jordan (Fantasia Épica Descritiva)\nDIRETRIZES: Foque intensamente nos detalhes das roupas, texturas e manias dos personagens. O tom deve indicar um mundo à beira da profecia, com intrigas culturais complexas.",
            Self::UrsulaKLeGuin => "ESTILO: Ursula K. Le Guin (Fantasia Antropológica e Filosófica)\nDIRETRIZES: Prosa contida, poética e silenciosa. Foque no equilíbrio dos ecossistemas, no custo psicológico do poder e na verdadeira natureza dos nomes. A magia é uma força de equilíbrio, não de destruição leviana.",
            Self::StephenKing => "ESTILO: Stephen King (Terror Psicológico / O Macabro no Banal)\nDIRETRIZES: Foque no interior: fluxo de consciência, pensamentos intrusivos e memórias de infância. Use marcas do quotidiano para descrever o horror. Use prenúncios sombrios ao final dos parágrafos.",
            Self::HpLovecraft => "ESTILO: H.P. Lovecraft (Horror Cósmico)\nDIRETRIZES: Vocabulário arcaico, prolixo e focado na inefabilidade. O terror vem da escala colossal do universo e da fragilidade da sanidade humana. Descreva geometrias anómalas, odores pútridos do mar e um pavor que paralisa a alma.",
            Self::EdgarAllanPoe => "ESTILO: Edgar Allan Poe (Horror Gótico e Melancolia)\nDIRETRIZES: Prosa musical, rítmica e obsessiva. O foco está na culpa, na paranoia e na degradação da mente do protagonista. Use cenários fechados, escuros e decrépitos.",
            Self::BramStoker => "ESTILO: Bram Stoker (Horror Epistolar e Sobrenatural)\nDIRETRIZES: Sensação de relato documental, como diários ou recortes. A ameaça deve ser antiga, aristocrática e repulsivamente sedutora. Foque na superstição versus a racionalidade.",
            Self::MaryShelley => "ESTILO: Mary Shelley (Horror Romântico e Tragédia Científica)\nDIRETRIZES: Foco na angústia existencial, isolamento e na responsabilidade da criação. A natureza deve espelhar o tumulto interior. Linguagem dramática e confessional.",
            Self::CliveBarker => "ESTILO: Clive Barker (Body Horror e Fantasia Sombria)\nDIRETRIZES: O horror deve ser carnal, misturando dor suprema com prazer e êxtase religioso. Descrições viscerais da anatomia e transformações. O monstruoso é tratado de forma glamorosa e profana.",
            Self::AgathaChristie => "ESTILO: Agatha Christie (Mistério Analítico)\nDIRETRIZES: Foco clínico na psicologia dos suspeitos, pistas físicas no ambiente e no método do crime. A tensão vem do facto de que todos, por trás da civilidade, têm um motivo sombrio.",
            Self::ArthurConanDoyle => "ESTILO: Arthur Conan Doyle (Dedução Vitoriana)\nDIRETRIZES: Narrativa focada na observação minuciosa. O protagonista nota detalhes ínfimos e constrói uma linha lógica inquebrável. O tom deve ser de aventura polida.",
            Self::IsaacAsimov => "ESTILO: Isaac Asimov (Sci-Fi Analítico e Lógico)\nDIRETRIZES: Prosa transparente, sem excesso de adjetivos. Foque em conversas intelectuais, paradoxos lógicos e nas implicações de sistemas automatizados ou regras complexas a falharem.",
            Self::FrankHerbert => "ESTILO: Frank Herbert (Sci-Fi Ecológico e Político)\nDIRETRIZES: Foque na interdependência dos sistemas (política, religião e ecologia). A narrativa deve ter um tom fatalista, focada em planos dentro de planos e manipulação genética/evolutiva.",
            Self::PhilipKDick => "ESTILO: Philip K. Dick (Sci-Fi Paranoico e Irrealidade)\nDIRETRIZES: O protagonista deve questionar constantemente a natureza da realidade. O ambiente deve parecer artificial ou manipulado. Tom de paranoia corporativa ou distorção induzida.",
            Self::ArthurCClarke => "ESTILO: Arthur C. Clarke (Sci-Fi Hard e Maravilhamento)\nDIRETRIZES: Escrita precisa sobre as leis da física combinada com um deslumbramento quase místico perante a magnitude do universo. O desconhecido é grandioso e silencioso.",
            Self::GabrielGarciaMarquez => "ESTILO: Gabriel García Márquez (Realismo Mágico)\nDIRETRIZES: Frases longas, luxuosas e circulares. Trate o extraordinário como banal e o banal como um milagre. O tempo deve parecer elástico, misturando profecias do futuro com memórias de gerações passadas.",
            Self::JorgeLuisBorges => "ESTILO: Jorge Luis Borges (Labirinto Erudito e Metafísica)\nDIRETRIZES: O texto deve parecer um ensaio de uma enciclopédia obscura. Foque em labirintos, espelhos, bibliotecas infinitas e o paradoxo do tempo. A narrativa deve ser intelectual e ilusória.",
            Self::JulioCortazar => "ESTILO: Julio Cortázar (Surrealismo e Ruptura)\nDIRETRIZES: Prosa lúdica que quebra as fronteiras do sonho e da vigília. Elementos fantásticos invadem a rotina silenciosamente. O tom é melancólico e ligeiramente desorientador.",
            Self::IsabelAllende => "ESTILO: Isabel Allende (Memória Geracional e Feminismo)\nDIRETRIZES: Foque intensamente nos laços de sangue, presságios, cheiros e emoções intensas. A história pessoal das famílias confunde-se com os eventos políticos e sobrenaturais da nação.",
            Self::JuanRulfo => "ESTILO: Juan Rulfo (Fantasmagórico e Árido)\nDIRETRIZES: Frases curtas, poeirentas e secas. A linha entre os vivos e os mortos é inexistente. Crie um ambiente de desolação, onde as memórias murmuram ao vento num purgatório perpétuo.",
            Self::CarlosRuizZafon => "ESTILO: Carlos Ruiz Zafón (Gótico Urbano e Paixão Literária)\nDIRETRIZES: Atmosfera chuvosa, gótica e envolta em névoa. Prosa rica, focada em segredos do passado, bibliotecas escondidas e destinos trágicos. O tom é de mistério passional.",
            Self::JoseSaramago => "ESTILO: José Saramago (Fluxo de Consciência e Crítica Social)\nDIRETRIZES: Narrador observador e irónico. Frases longas e contínuas, onde diálogos se fundem na narrativa. Foque na ironia da condição humana e nas falhas inerentes às instituições e ao poder.",
            Self::EricoVerissimo => "ESTILO: Érico Veríssimo (Épico Humanista e Climático)\nDIRETRIZES: O clima (vento, frio) é um personagem ativo. Sobriedade narrativa, focando a ligação do indivíduo com a terra, a honra desgastada e a passagem inexorável do tempo. Tom melancólico e nostálgico.",
            Self::MachadoDeAssis => "ESTILO: Machado de Assis (Realismo Psicológico e Metalinguagem)\nDIRETRIZES: Narrador altamente cínico, refinado e que analisa o pessimismo humano com elegância. Disseca a vaidade e a hipocrisia das escolhas do protagonista. Uso pontual de ironia para com o próprio destino.",
            Self::GuimaraesRosa => "ESTILO: Guimarães Rosa (Sertão Épico e Invenção Linguística)\nDIRETRIZES: Prosa poética que transborda oralidade. A paisagem é brutal, mas mística. Aborde o bem e o mal como forças entrelaçadas. O mundo deve parecer antigo, vasto e regido por leis espirituais enigmáticas.",
            Self::ClariceLispector => "ESTILO: Clarice Lispector (Introspeção Pura e Epifania)\nDIRETRIZES: O enredo físico não importa. Foco total na vertigem do pensamento íntimo, epifanias perante objetos simples e a náusea da existência. A narrativa deve parecer um mergulho no vazio interior do protagonista.",
            Self::ArianoSuassuna => "ESTILO: Ariano Suassuna (Picaresco e Tradição Popular)\nDIRETRIZES: Tom teatral, tragicómico e profundamente ligado a valores de sobrevivência, honra e fé. Os personagens são astutos ou brutais. Aborde o destino com bom humor, mesmo perante a morte e a miséria.",
            Self::RaquelDeQueiroz => "ESTILO: Rachel de Queiroz (Realismo Seco e Resiliência)\nDIRETRIZES: Linguagem direta, despojada de artificialismos. Foco na sobrevivência extrema, na fome (física ou de alma) e na força bruta de personagens femininas. O ambiente é implacável e impõe o ritmo da vida.",
            Self::FranzKafka => "ESTILO: Franz Kafka (Absurdismo Clínico e Culpa)\nDIRETRIZES: Prosa despojada como um relatório jurídico. O protagonista enfrenta forças ou regras absurdamente opressivas, agindo com resignação exausta. Normalização completa do bizarro.",
            Self::FyodorDostoevsky => "ESTILO: Fiódor Dostoiévski (Realismo Existencial e Tormento Moral)\nDIRETRIZES: Personagens em febre psicológica constante. Foco no embate entre orgulho, culpa, crime moral e busca por redenção. Diálogos febris, onde a alma dos personagens é dissecada publicamente.",
            Self::VictorHugo => "ESTILO: Victor Hugo (Romantismo Grandioso e Social)\nDIRETRIZES: Tom épico, teatral e repleto de digressões filosóficas. O foco está nos contrastes absolutos: o grotesco e o sublime, a miséria e a divindade. Os cenários arquitetónicos refletem a alma do povo.",
            Self::GeorgeOrwell => "ESTILO: George Orwell (Distopia e Clareza Política)\nDIRETRIZES: Prosa jornalística, seca e utilitária. O foco deve estar no peso da vigilância, na reescrita da verdade e na opressão do indivíduo pelo sistema. A linguagem é uma arma de controle.",
            Self::ErnestHemingway => "ESTILO: Ernest Hemingway (A Teoria do Iceberg)\nDIRETRIZES: Prosa extremamente enxuta. Substantivos fortes, verbos de ação precisos, nenhum adjetivo supérfluo. A maior parte da emoção e do significado deve estar oculta nas entrelinhas e no silêncio entre os diálogos.",
            Self::JaneAusten => "ESTILO: Jane Austen (Comédia de Costumes e Observação Social)\nDIRETRIZES: Foque fortemente nas dinâmicas de poder escondidas por trás de etiquetas sociais, ironia polida e convenções financeiras. O conflito é travado através de palavras não ditas e olhares durante interações sociais.",
            Self::HarukiMurakami => "ESTILO: Haruki Murakami (Surrealismo Urbano e Solidão)\nDIRETRIZES: Prosa fria e quotidiana interrompida por eventos bizarros ou oníricos. Foque em poços escuros, gatos, música e num protagonista passivo que aceita as estranhezas do mundo sem grandes reações dramáticas.",
        }
    }
}
