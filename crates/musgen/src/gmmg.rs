
// reference: https://archive.bridgesmathart.org/2000/bridges2000-193.pdf
// name of the article: Maximally Even Sets by Richard Krantz, Jack Douthett, John Clough
const fn scale(offset: i32) ->  [i32; 7] {
    let mut scale = [0; 7];
    let mut i = 0;
    while i < 7 {
        scale[i] = ((i as i32) * 12 + offset) / 7;
        i += 1;
    }
    scale
}

const MAJOR: [i32; 7] = scale(5);
const MINOR: [i32; 7] = scale(2);

