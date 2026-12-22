# Ripartenza del laboratorio di sicurezza FTTH

Aggiornamento del 22 dicembre 2026. Sessione sospesa su richiesta del titolare.
Questo documento conserva requisiti e verifiche per una futura ripartenza.
Il progetto di antifurto e l’esercitazione sono ancora lontani dal completamento.

## Punto di ripartenza

L’ultima fase di lavoro che il titolare ricorda è la configurazione del sito.
Durante questa sessione il pannello web ha caricato dati del laboratorio,
mostrando API ONLINE, OPENSTACK ONLINE, CENTRAL-01 e CAB-A/B/C attivi,
topologia UNCHANGED e isolamento PASS.

Il flusso documentato è browser, frontend/reverse proxy ALEX, API RAGNO su
Yggdrasil, OpenStack e PostgreSQL AAA. Il frontend non legge direttamente il DB.

Le letture eseguite dal titolare hanno confermato quattro VM in esecuzione,
metadati con quei nomi, reti FS-MGMT-A/B/C e FS-LINE-A/B/C presenti in OVN
e porta di gestione CAB-A con up=true. Non è stato eseguito un nuovo collaudo
dall’interno delle VM. Il PASS del pannello segue il modello di prova storica
e topologia invariata descritto in [NEUTRON-TOPOLOGY.md](NEUTRON-TOPOLOGY.md)
e [RAGNO-FINAL-HANDOFF.md](RAGNO-FINAL-HANDOFF.md). Non attesta un nuovo attacco
o una nuova verifica interna del 22 dicembre.

Il ping effettuato da un namespace metadata del server non ha ricevuto risposte.
La documentazione consente ICMP e TCP 22 verso ogni CAB soltanto dal relativo
indirizzo di gestione della centrale. Quel ping non ripete quindi il percorso
del collaudo previsto e non dimostra, da solo, un guasto. Le regole correnti
non sono state confrontate integralmente con quelle del rapporto storico.

## Tre fasi richieste

1. **Difesa fisica.** Rappresentare manomissione del lucchetto/apertura armadio,
   registrare l’evento, attivare un allarme sonoro e mostrarlo sul pannello.
   Il titolare riferisce di avere già acquistato un dispositivo acustico.
   Identificazione del modello ricevuto, specifiche elettriche, alimentazione,
   interfaccia di comando PC e cablaggio restano da verificare.
2. **Difesa informatica.** Preparare un’esercitazione controllata di intrusione
   dall’armadio verso gli altri nodi e la centrale, con un agente avversario
   guidato da LLM e una LLM difensiva nella centrale. Il caso narrativo di
   laboratorio è chiamato Romoletto e include un ingresso tramite USB.
   Il pannello dovrà rappresentare eventi ed effetti misurati delle prove.
   Canale di collaudo nelle VM, ruoli dei nodi, limiti ed arresto della prova
   restano da definire. Non risultano collaudati uno sciame d’attacco,
   la propagazione fra nodi o una risposta difensiva automatica.
3. **Protezione dei dati.** Valutare il confine del nodo database separato e
   le difese Linux dichiarate dal titolare, incluse nftables, Yggdrasil e
   Fail2ban. Il database operativo non è un bersaglio di prova già approvato
   da questo appunto. Perimetro e impatto delle prove vanno definiti prima
   dell’esecuzione, nel rispetto delle regole DB esistenti.

## Sirena e controllo remoto ancora da progettare

Il titolare chiede un «antifurto che si scollega via internet».
La frase è conservata come requisito da chiarire alla ripresa. Non è stato
deciso se si intenda disinserimento remoto dell’antifurto oppure isolamento
del nodo. Nessun comando remoto, circuito, collegamento PC o sirena funzionante
è stato implementato o collaudato durante questa sessione.

Lo screenshot dell’acquisto non è archiviato in questo repository pubblico.
Non pubblicare dati dell’ordine, recapiti, indirizzi operativi o credenziali.

## Uso degli strumenti di sicurezza

L’attivazione del selettore Daybreak in Codex CLI non prova l’esecuzione del
laboratorio, l’accesso a prodotti Red Team o il funzionamento di attacchi
distribuiti. Le attività richieste restano esercitazioni difensive autorizzate
entro un perimetro di laboratorio esplicito.

## Ripresa futura

- Leggere questo documento prima di ripetere l’inventario o modificare la rete.
- Identificare il dispositivo acustico e chiarire il requisito del controllo remoto.
- Definire un accesso di collaudo alle VM senza alterare l’isolamento per tentativi.
- Preparare una fase alla volta con evidenze sul pannello e criteri di arresto.

Nessun attacco, installazione, modifica di firewall/reti, distribuzione software,
variazione del database o modifica dell’architettura è stato effettuato nella
sessione. Le prove precedenti restano storiche con i loro timestamp originali.
