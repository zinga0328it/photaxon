ALTER TABLE physical_asset_records
    DROP CONSTRAINT IF EXISTS physical_asset_records_asset_kind_operational_code_key;

CREATE UNIQUE INDEX IF NOT EXISTS physical_asset_non_cabinet_code_unique
    ON physical_asset_records(asset_kind,operational_code)
    WHERE asset_kind <> 'CABINET';

CREATE UNIQUE INDEX IF NOT EXISTS physical_cabinet_network_identity_unique
    ON physical_asset_records(
        lower(btrim(operational_code)),
        lower(btrim(attributes #>> '{asset,details,central_area}')),
        COALESCE(
            CASE upper(btrim(attributes #>> '{asset,details,technology}'))
                WHEN 'FIBRA' THEN 'FTTH'
                ELSE upper(btrim(attributes #>> '{asset,details,technology}'))
            END,
            'DA_VERIFICARE'
        )
    )
    WHERE asset_kind='CABINET'
      AND NULLIF(btrim(operational_code),'') IS NOT NULL
      AND NULLIF(btrim(attributes #>> '{asset,details,central_area}'),'') IS NOT NULL;

INSERT INTO schema_migrations(version)
VALUES ('017_cabinet_network_identity.sql')
ON CONFLICT(version) DO NOTHING;
