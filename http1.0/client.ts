import { readFile } from "node:fs/promises";

async function get() {
  const url = new URL("http://localhost:18888");

  // GET
  // const res = await fetch(url);
  // console.log(res.status);
  // console.log(res.headers);
  // const data = await res.text();
  // console.log(data);

  // GET with query
  // url.searchParams.append("query", "hello world");
  // const res = await fetch(url);
  // console.log(await res.text());

  // HEAD
  // const req = new Request("http://localhost:18888", {
  //   method: "HEAD",
  // });
  // const res = await fetch(req);
  // console.log(res.headers);

  // POST
  // const params = new URLSearchParams();
  // params.append("name", "John Henry");
  // const res = await fetch(url, {
  //   method: "POST",
  //   headers: {
  //     "Content-Type": "application/x-www-form-urlencoded",
  //   },
  //   body: params.toString(),
  // });
  // console.log(await res.text());

  // POST plain/text
  // const textContent = await readFile("echo.go");
  // const res = await fetch(url, {
  //   method: "POST",
  //   headers: {
  //     "Content-Type": "text/plain",
  //   },
  //   body: textContent,
  // });
  // console.log(await res.text());

  // POST multipart/form-data
  // const content = await readFile("icon.png");
  // const formData = new FormData();
  // formData.append(
  //   "image",
  //   new File([content], "icon.png", { type: "image/png" })
  // );
  // formData.append("name", "icon.png");
  // const res = await fetch(url, {
  //   method: "POST",
  //   body: formData,
  // });
  // console.log(await res.text());

  // Cookie
}

get();
