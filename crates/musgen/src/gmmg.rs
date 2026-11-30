// graph method music generation
// node based system
// graphs in rust sucks
// you can find graph implementation in giraffe.rs

/*
Core idea:

    We have two graphs: one for core notes (generates once at the biginning) and
other one for melodic transitions.
    Choose first root and perfrom probabilistic grap traverse. After some count of choosen notes ->
choose new root with first graph, recalculate weights of second graph and continue right before composition finalized.
 */

use common::protocol::Mode;

const DEGREES: usize = 7;
