import init, { render_frame, init_game, frame_buffer_pointer, Game } from "./pkg/occluder_test.js";

const { memory } = await init();

let x = 0;
let y = 0;
let game_screen: HTMLCanvasElement = document.querySelector("#game_screen")!;
const ctx = game_screen.getContext("2d")!;

game_screen.addEventListener("pointermove", (e) => {
    const rect = game_screen.getBoundingClientRect();

    x = (e.clientX - rect.left) * (game_screen.width / rect.width);
    y = (e.clientY - rect.top) * (game_screen.height / rect.height);
})

let game = init_game();

let width = 256;
let height = 144;
let size = width * height * 4;


function createImageData(game: Game): ImageData {
    let pointer = frame_buffer_pointer(game);
    const frame_buffer = new Uint8ClampedArray(
        memory.buffer,
        pointer,
        size,
    );
    return new ImageData(frame_buffer, width, height);
}

let imageData = createImageData(game);

const render = () => {
    render_frame(game, x, y);

    if (imageData.data.buffer !== memory.buffer) {
        imageData = createImageData(game);
    }
    
    ctx.putImageData(imageData, 0, 0);
    requestAnimationFrame(render);
};

requestAnimationFrame(render);