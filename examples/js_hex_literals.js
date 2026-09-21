// Run: tetherscript js examples/js_hex_literals.js
// Expected output: hex case matched: 16777216 255
const mask = 0x1000000;
switch (mask) {
    case 0x1000000:
        console.log("hex case matched:", mask, 0XfF);
        break;
    default:
        throw "hexadecimal case did not match";
}
