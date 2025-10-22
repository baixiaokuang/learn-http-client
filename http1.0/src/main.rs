fn main() -> Result<(), Box<dyn std::error::Error>> {
    // GET
    // let res = reqwest::blocking::get("http://localhost:18888")?;
    // println!("Status: {}", res.status());
    // println!("Headers:\n{:#?}", res.headers());
    // let body = res.text()?;
    // println!("Body:\n{}", body);

    // GET with query
    // let url = reqwest::Url::parse_with_params(
    //     "http://localhost:18888",
    //     &[("query", "hello world")],
    // )?;
    // let res = reqwest::blocking::get(url)?;
    // let body = res.text()?;
    // println!("{}", body);

    // HEAD
    // let client = reqwest::blocking::Client::new();
    // let res = client.head("http://localhost:18888").send()?;
    // println!("Headers:\n{:#?}", res.headers());

    // POST with form data
    // let client = reqwest::blocking::Client::new();
    // let params = [("query", "hello world")];
    // let res = client
    //     .post("http://localhost:18888")
    //     .form(&params)
    //     .send()?;
    // let body = res.text()?;
    // println!("{}", body);

    // POST plain/text
    // let client = reqwest::blocking::Client::new();
    // let file_content = std::fs::read("echo.go")?;
    // let res = client
    //     .post("http://localhost:18888")
    //     .header("Content-Type", "text/plain")
    //     .body(file_content)
    //     .send()?;
    // let body = res.text()?;
    // println!("{}", body);

    // POST multipart/form-data
    let client = reqwest::blocking::Client::new();
    let form = reqwest::blocking::multipart::Form::new()
        .text("name", "John Jackson")
        .file("thumbnail", "icon.png")?;
    let res = client
        .post("http://localhost:18888")
        .multipart(form)
        .send()?;
    let body = res.text()?;
    println!("{}", body);

    Ok(())
}
