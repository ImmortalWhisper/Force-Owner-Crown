-- Sunbird stores channels under a zero-padded guild:channel key.
-- The DM prefix is zero and cannot match a guild. Use the primary keys
-- for lookups and only decode the active guild's JSON.
SELECT COALESCE(
    json_extract(CAST(g.v AS TEXT), '$.properties.owner_id'),
    json_extract(CAST(g.v AS TEXT), '$.owner_id')
)
FROM guilds AS g
WHERE g.k = (
    SELECT substr(c.k, 1, 20) FROM channels AS c
    WHERE c.k IN (SELECT k || ':' || ?1 FROM guilds)
    LIMIT 1
)
AND g.k <> '00000000000000000000'
AND json_valid(CAST(g.v AS TEXT))
