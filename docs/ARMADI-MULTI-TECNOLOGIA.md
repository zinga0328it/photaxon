# Armadi multi-tecnologia (sorgenti e stato operativo)

L'inventario è `physical_asset_records` su PostgreSQL AAA, non un nuovo DB.
Un armadio resta un `PhysicalAsset` con ID interno, numero operativo,
indirizzo e GPS propri; `central_area` è un riferimento logico testuale
condivisibile, non un indirizzo né una relazione verificata. `cabinet_type`
descrive l'apparato (per esempio ARLO/CRO); `technology` è indipendente e
accetta `RAME`, `FTTC`, `FTTH` (anche input `FIBRA`), `IBRIDO`,
`DA_VERIFICARE`. Il numero operativo può ripetersi nella stessa centrale per
reti diverse: `10 RAME` e `10 FTTH` sono asset distinti, selezionabili tramite
centrale + numero + tecnologia. Gli ID interni restano distinti. Non vengono
creati legami o connettività ottica dalla tecnologia.

La migrazione `017_cabinet_network_identity.sql` conserva l'unicità del codice
per gli altri asset e la sostituisce per i CABINET con l'identità centrale +
numero operativo + tecnologia. Create/update richiedono una tecnologia
esplicita, anche `DA_VERIFICARE`; i vecchi client che la omettono vengono respinti in scrittura
per evitare di sovrascrivere una classificazione. Le letture di armadi con
campo mancante o nullo mostrano `DA_VERIFICARE` senza aggiornare AAA. Un valore
non riconosciuto già memorizzato non viene reinterpretato. Gli asset legacy
possono avere indirizzo nullo e `LEGACY_INCOMPLETE`; per un nuovo asset misurato
restano obbligatori via, civico, CAP, comune e provincia. Il GPS è facoltativo,
mai ereditato o inventato.

Il tool MCP di sola lettura `list_physical_cabinets` usa lo stesso registro:
- `cabinet_number` corrispondenza esatta del numero operativo; `technology`
  opzionale; `central_area` corrispondenza esatta senza distinzione
  maiuscole/minuscole; `address` sottostringa letterale nei campi di indirizzo.
  Filtri combinati con AND, sugli attributi del singolo armadio.
- `after` è il cursore esclusivo restituito in `next_after`. Ogni chiamata
  esamina al massimo 1000 armadi e restituisce al massimo 100 risultati. Seguire
  sempre `next_after`, anche se `items` è vuoto; fine quando è null.
- La stessa lettura è disponibile nell'API autenticata con GET
  `/api/v1/physical-cabinets` e `/api/v1/internal/physical-cabinets`. I parametri
  query sono `cabinet_number`, `technology`, `central_area`, `address` e
  `after`; la risposta contiene `cabinets` e `next_after`. L'elenco API legacy
  `/api/v1/cabinets` resta invariato. Il frontend non è presente in questo
  repository.
- I tool fisici esistenti gestiscono creazione, lettura, revisione,
  autorizzazione, audit e idempotenza. `asset_id` resta la chiave interna.
  Per un CABINET, la stessa coppia numero/centrale è ammessa solo per tecnologie
  diverse; doppioni con stessa centrale, numero e tecnologia vanno riconciliati.
  Tecnologia legacy mancante o nulla partecipa all'identità come
  `DA_VERIFICARE`, evitando duplicati con nuovi asset esplicitamente non
  verificati.
  Aggiornamenti di asset referenziati restano bloccati.
- Per registrare un armadio Lia riusa `create_physical_cabinet`, passando il
  numero come `operational_code`, la tecnologia esplicita, la centrale e
  l'indirizzo di quell'apparato. Se mancano dati obbligatori dell'indirizzo o
  `cabinet_type`, deve chiederli; non ricava via, coordinate o tipologia dalla
  centrale. Per trovare “10 FIBRA” usa `list_physical_cabinets` con
  `cabinet_number=10`, `technology=FTTH` e la centrale.

La prova transazionale ha creato due armadi sintetici con numero 10 e centrale
in comune, reti RAME e FTTH e indirizzi distinti; la ricerca ha individuato
ciascun apparato. Il test è stato annullato con `ROLLBACK` e seguito da
verifica dell'assenza di residui. La visibilità dello strumento in ChatGPT è
stata confermata dall'utente.
