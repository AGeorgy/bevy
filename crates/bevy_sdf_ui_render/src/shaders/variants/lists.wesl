import package::shaders::gradients::styles;
import package::shaders::variants::grid::tile_index;

// Offsets and indices are scalar lanes relative to the first packed vector.
fn list_word(slot:u32)->u32 {
    let base=u32(styles[0].w)+1u;
    return u32(styles[base+slot/4u][slot%4u]);
}

fn list_range(pixel:vec2<f32>)->vec2<u32> {
    let cell=tile_index(pixel);
    return vec2(list_word(cell),list_word(cell+1u));
}

// Draw splits restart the interpreter but retain global expression indices.
// Seek past earlier draws only when the cursor lags behind the current entry.
fn list_seek(cursor:u32,end:u32,entry:u32)->u32 {
    var lo=cursor;
    var hi=end;
    while lo<hi {
        let middle=lo+(hi-lo)/2u;
        if list_word(middle)<entry {lo=middle+1u;} else {hi=middle;}
    }
    return lo;
}
