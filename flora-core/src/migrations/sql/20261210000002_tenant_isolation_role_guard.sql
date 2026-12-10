-- 167 follow-up: append-only guard for the FORCE RLS migration role.
--
-- Superusers and BYPASSRLS roles bypass RLS; a table owner without those
-- attributes is subject to FORCE and would see zero rows, breaking
-- authentication before a tenant GUC exists. This guard is a separate
-- migration so the already-applied tenant-isolation migrations keep their
-- sqlx checksums. Under the documented superuser migration role it is a no-op.
DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_roles
        WHERE rolname = current_user AND (rolsuper OR rolbypassrls)
    ) THEN
        RAISE EXCEPTION
            'tenant isolation requires a superuser or BYPASSRLS migration role; current role % would be subject to FORCE RLS',
            current_user;
    END IF;
END $$;
