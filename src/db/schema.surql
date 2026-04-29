-- ============================================================
-- TABLES DE ENTIDADES NARRATIVAS
-- ============================================================

DEFINE TABLE IF NOT EXISTS person SCHEMAFULL;
DEFINE FIELD IF NOT EXISTS name          ON person TYPE string;
DEFINE FIELD IF NOT EXISTS role          ON person TYPE string;
DEFINE FIELD IF NOT EXISTS status        ON person TYPE string;
DEFINE FIELD IF NOT EXISTS inventory     ON person TYPE array DEFAULT [];
DEFINE FIELD IF NOT EXISTS affected_by   ON person TYPE array DEFAULT [];
DEFINE FIELD IF NOT EXISTS summary       ON person TYPE option<string>;
DEFINE FIELD IF NOT EXISTS tags          ON person TYPE array DEFAULT [];

DEFINE TABLE IF NOT EXISTS place SCHEMAFULL;
DEFINE FIELD IF NOT EXISTS name             ON place TYPE string;
DEFINE FIELD IF NOT EXISTS category         ON place TYPE string;
DEFINE FIELD IF NOT EXISTS status           ON place TYPE string;
DEFINE FIELD IF NOT EXISTS connected_places ON place TYPE array DEFAULT [];
DEFINE FIELD IF NOT EXISTS affected_by      ON place TYPE array DEFAULT [];
DEFINE FIELD IF NOT EXISTS summary          ON place TYPE option<string>;
DEFINE FIELD IF NOT EXISTS tags             ON place TYPE array DEFAULT [];

DEFINE TABLE IF NOT EXISTS object SCHEMAFULL;
DEFINE FIELD IF NOT EXISTS name         ON object TYPE string;
DEFINE FIELD IF NOT EXISTS object_type  ON object TYPE object;
DEFINE FIELD IF NOT EXISTS state        ON object TYPE string;
DEFINE FIELD IF NOT EXISTS owner        ON object TYPE option<record<person>>;
DEFINE FIELD IF NOT EXISTS location     ON object TYPE option<record<place>>;
DEFINE FIELD IF NOT EXISTS affected_by  ON object TYPE array DEFAULT [];
DEFINE FIELD IF NOT EXISTS summary      ON object TYPE option<string>;
DEFINE FIELD IF NOT EXISTS tags         ON object TYPE array DEFAULT [];

DEFINE TABLE IF NOT EXISTS event SCHEMAFULL;
DEFINE FIELD IF NOT EXISTS description  ON event TYPE string;
DEFINE FIELD IF NOT EXISTS place        ON event TYPE option<record<place>>;
DEFINE FIELD IF NOT EXISTS time_offset  ON event TYPE int;
DEFINE FIELD IF NOT EXISTS sub_chain    ON event TYPE option<record<chain>>;
DEFINE FIELD IF NOT EXISTS summary      ON event TYPE option<string>;
DEFINE FIELD IF NOT EXISTS tags         ON event TYPE array DEFAULT [];
DEFINE FIELD IF NOT EXISTS embedding    ON event TYPE option<array>;

DEFINE TABLE IF NOT EXISTS chain SCHEMAFULL;
DEFINE FIELD IF NOT EXISTS title        ON chain TYPE string;
DEFINE FIELD IF NOT EXISTS parent_chain ON chain TYPE option<record<chain>>;
DEFINE FIELD IF NOT EXISTS status       ON chain TYPE string DEFAULT 'Draft';
DEFINE FIELD IF NOT EXISTS summary      ON chain TYPE option<string>;
DEFINE FIELD IF NOT EXISTS tags         ON chain TYPE array DEFAULT [];
DEFINE FIELD IF NOT EXISTS embedding    ON chain TYPE option<array>;
DEFINE FIELD IF NOT EXISTS scene_choices ON chain TYPE array DEFAULT [];
DEFINE FIELD IF NOT EXISTS auto_choice   ON chain TYPE option<int>;
DEFINE FIELD IF NOT EXISTS prologue      ON chain TYPE option<string>;

-- sub-campos do objeto inline event
DEFINE FIELD IF NOT EXISTS event                ON chain TYPE object;
DEFINE FIELD IF NOT EXISTS event.description    ON chain TYPE string;
DEFINE FIELD IF NOT EXISTS event.place          ON chain TYPE option<record<place>>;
DEFINE FIELD IF NOT EXISTS event.time_offset    ON chain TYPE int DEFAULT 0;
DEFINE FIELD IF NOT EXISTS event.sub_chain      ON chain TYPE option<record<chain>>;
DEFINE FIELD IF NOT EXISTS event.summary        ON chain TYPE option<string>;
DEFINE FIELD IF NOT EXISTS event.tags           ON chain TYPE array DEFAULT [];
DEFINE FIELD IF NOT EXISTS event.embedding      ON chain TYPE option<array>;

-- sub-campos do objeto inline consequence
DEFINE FIELD IF NOT EXISTS consequence               ON chain TYPE object;
DEFINE FIELD IF NOT EXISTS consequence.event_id      ON chain TYPE option<record<event>>;
DEFINE FIELD IF NOT EXISTS consequence.event_summary ON chain TYPE option<string>;
DEFINE FIELD IF NOT EXISTS consequence.changes       ON chain TYPE array DEFAULT [];

-- sub-campos do objeto inline choice (opcional)
DEFINE FIELD IF NOT EXISTS choice                    ON chain TYPE option<object>;
DEFINE FIELD IF NOT EXISTS choice.text               ON chain TYPE option<string>;
DEFINE FIELD IF NOT EXISTS choice.requirements       ON chain TYPE option<array>;
DEFINE FIELD IF NOT EXISTS choice.target_chain       ON chain TYPE option<record<chain>>;

DEFINE TABLE IF NOT EXISTS consequence SCHEMAFULL;
DEFINE FIELD IF NOT EXISTS event_id      ON consequence TYPE option<record<event>>;
DEFINE FIELD IF NOT EXISTS event_summary ON consequence TYPE option<string>;
DEFINE FIELD IF NOT EXISTS changes       ON consequence TYPE array DEFAULT [];

-- ============================================================
-- INDICES DE TEXTO PARA BUSCA RAPIDA
-- ============================================================

DEFINE INDEX IF NOT EXISTS idx_person_name  ON person  FIELDS name;
DEFINE INDEX IF NOT EXISTS idx_place_name   ON place   FIELDS name;
DEFINE INDEX IF NOT EXISTS idx_object_name  ON object  FIELDS name;
DEFINE INDEX IF NOT EXISTS idx_chain_title  ON chain   FIELDS title;
DEFINE INDEX IF NOT EXISTS idx_chain_status ON chain   FIELDS status;
DEFINE INDEX IF NOT EXISTS idx_chain_tags   ON chain   FIELDS tags;
DEFINE INDEX IF NOT EXISTS idx_person_tags  ON person  FIELDS tags;
DEFINE INDEX IF NOT EXISTS idx_place_tags   ON place   FIELDS tags;

-- ============================================================
-- INDICE VETORIAL (embeddings) -- dimensao 1536 (OpenAI ada-002)
-- Troque a dimensao se usar outro provider (ex: 768 para nomic-embed)
-- ============================================================

DEFINE INDEX IF NOT EXISTS idx_chain_embedding
    ON chain FIELDS embedding
    MTREE DIMENSION 1536;

DEFINE INDEX IF NOT EXISTS idx_event_embedding
    ON event FIELDS embedding
    MTREE DIMENSION 1536;

-- ============================================================
-- TABELAS DE RELACOES (GRAFO)
-- ============================================================

-- chain -[involves]-> person  (quem aparece na cena)
DEFINE TABLE IF NOT EXISTS involves SCHEMALESS TYPE RELATION IN chain OUT person;

-- event -[occurred_at]-> place
DEFINE TABLE IF NOT EXISTS occurred_at SCHEMALESS TYPE RELATION IN event OUT place;

-- consequence -[caused_by]-> event
DEFINE TABLE IF NOT EXISTS caused_by SCHEMALESS TYPE RELATION IN consequence OUT event;

-- consequence -[affected]-> person|place|object
DEFINE TABLE IF NOT EXISTS affected SCHEMALESS TYPE RELATION;

-- place -[connected_to]-> place  (grafo geografico)
DEFINE TABLE IF NOT EXISTS connected_to SCHEMALESS TYPE RELATION IN place OUT place;

-- chain -[leads_to]-> chain  (via choice)
DEFINE TABLE IF NOT EXISTS leads_to SCHEMALESS TYPE RELATION IN chain OUT chain;
