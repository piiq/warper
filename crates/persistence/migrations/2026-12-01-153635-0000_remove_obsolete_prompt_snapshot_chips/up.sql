UPDATE blocks
SET prompt_snapshot = json_set(
    prompt_snapshot,
    '$.chips',
    json((
        SELECT json_group_array(json(chip))
        FROM (
            SELECT value AS chip
            FROM json_each(blocks.prompt_snapshot, '$.chips')
            WHERE COALESCE(json_extract(value, '$.kind'), '') NOT IN ('Ssh', 'Subshell', 'RemoteLogin')
            ORDER BY key
        )
    ))
)
WHERE CASE WHEN json_valid(prompt_snapshot) THEN EXISTS (
    SELECT 1
    FROM json_each(blocks.prompt_snapshot, '$.chips')
    WHERE json_extract(value, '$.kind') IN ('Ssh', 'Subshell', 'RemoteLogin')
) ELSE FALSE END;
