use chrono::{Datelike, Local};
use laravel::auth::Auth;
use laravel::db;
use laravel::prelude::*;
use laravel::validation::Valid;
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::models::User;

const ROMAWI: [&str; 12] = [
    "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII",
];

#[laravel::input]
#[validate(authenticated)]
pub struct StoreSurat {
    #[validate(required, one_of(["SK", "UND", "ST"]))]
    kode: String,
    #[validate(required, max_length(200))]
    perihal: String,
}

#[derive(Serialize)]
struct Surat {
    nomor: String,
    perihal: String,
}

// seperti $user->can('...') di Spatie
pub async fn punya_izin(auth: Auth<User>, izin: &str) -> laravel::Result<bool> {
    let Some(user) = auth.user().await? else {
        return Ok(false);
    };
    let id = user.id;

    let jumlah = db::query!(
        "SELECT COUNT(*) FROM user_has_roles ur
         JOIN role_has_permissions rp ON rp.role_id = ur.role_id
         JOIN permissions p ON p.id = rp.permission_id
         WHERE ur.user_id = {id} AND p.name = {izin}"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);

    Ok(jumlah > 0)
}

#[laravel::auth::page(home)]
pub async fn index(auth: Auth<User>, cek: Auth<User>, cek_admin: Auth<User>) -> laravel::Result<Page> {
    laravel::abort_unless(punya_izin(auth, "surat.lihat").await?, 403)?;
    let bisa_buat = punya_izin(cek, "surat.buat").await?;
    let bisa_admin = punya_izin(cek_admin, "user.kelola").await?;

    let rows = db::query!("SELECT nomor, perihal FROM surat ORDER BY id DESC LIMIT 50")
        .select()
        .await?;

    let mut daftar = Vec::new();
    for row in rows {
        daftar.push(Surat {
            nomor: row.try_get("nomor")?,
            perihal: row.try_get("perihal")?,
        });
    }

    Ok(inertia::render("Surat/Index", props! { daftar, bisa_buat, bisa_admin }))
}

pub async fn store(
    auth: Auth<User>,
    Valid(form): Valid<StoreSurat>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(punya_izin(auth, "surat.buat").await?, 403)?;

    let hari_ini = Local::now();
    let tahun = hari_ini.year();
    let bulan = ROMAWI[hari_ini.month0() as usize];
    let kunci = format!("{}-{}", form.kode, tahun);

    db::transaction(async |tx| {
        let urut = db::query!(
            tx,
            "INSERT INTO penomoran (kunci, terakhir) VALUES ({kunci}, 1)
             ON CONFLICT (kunci) DO UPDATE SET terakhir = penomoran.terakhir + 1
             RETURNING terakhir"
        )
        .scalar::<i32>()
        .await?
        .unwrap_or(1);

        let nomor = format!("{urut:03}/{}/KANTOR/{bulan}/{tahun}", form.kode);
        let perihal = &form.perihal;

        db::query!(tx, "INSERT INTO surat (nomor, perihal) VALUES ({nomor}, {perihal})")
            .insert()
            .await?;

        Ok(())
    })
    .await?;

    Ok(Redirect::to("/surat"))
}