use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{admin, session, surat};

pub fn routes(route: &mut Router) {
    route.get("/", session::landing);

    // hanya untuk yang belum login
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", session::create);
        route.post("/login", session::store);
    });

    // wajib login
    route.middleware(Authenticate).group(|route| {
        route.get("/surat", surat::index);
        route.post("/surat", surat::store);
        route.post("/logout", session::destroy);
        route.get("/admin", admin::index);
        route.post("/admin/users", admin::store);
        route.post("/admin/role", admin::ubah_role);
        route.post("/admin/izin", admin::ubah_izin);
    });

    route.fallback(async || laravel::abort(404));
}