import init, { get_pixels } from "./pkg/occluder_test.js";

await init();

let x = 0;
let y = 0;
let game_screen: HTMLCanvasElement = document.querySelector("#game_screen")!;

game_screen.addEventListener("mousemove", (e) => {
    const rect = game_screen.getBoundingClientRect();

    x = (e.clientX - rect.left) * (game_screen.width / rect.width);
    y = (e.clientY - rect.top) * (game_screen.height / rect.height);
})
const render = () => {
    const ctx = game_screen.getContext("2d")!;

    const pixels = get_pixels(x, y);

    const imageData = new ImageData(
        new Uint8ClampedArray(pixels),
        256,
        144
    );
    
    ctx.fillStyle = "black";
    ctx.fillRect(0, 0, 256, 144);
    ctx.putImageData(imageData, 0, 0);
    requestAnimationFrame(render);
}
requestAnimationFrame(render);