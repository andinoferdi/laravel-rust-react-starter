use laravel::Application;
use laravel::prelude::*;
use laravel::testing::prelude::*;

fn app_with_probe() -> Application {
    app::testing::configure()
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/_probe", async |request: Request| request.is_secure().to_string());
                route.get("/_ip", async |request: Request| request.ip().to_string());
            });
        })
        .create()
}

#[laravel::test(app = app_with_probe)]
async fn https_forwarded_by_the_proxy_marks_the_request_secure(app: Application) {
    app.get("/_probe")
        .with_ip([10, 0, 0, 1])
        .await
        .assert_ok()
        .assert_see("false");

    app.get("/_probe")
        .with_ip([10, 0, 0, 1])
        .header("x-forwarded-proto", "https")
        .await
        .assert_ok()
        .assert_see("true");
}

#[laravel::test(app = app_with_probe)]
async fn the_client_ip_comes_from_the_proxy(app: Application) {
    app.get("/_ip")
        .with_ip([10, 0, 0, 1])
        .header("x-forwarded-for", "203.0.113.7")
        .await
        .assert_ok()
        .assert_see("203.0.113.7");
}
