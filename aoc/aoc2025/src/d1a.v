`timescale 1ns / 1ps

// This module implements the logic from the Rust function `d1a`.
// It calculates a position based on instructions and counts how many times the position becomes zero.
module d1a (
    input clk,
    input rst,

    // An instruction is considered valid for one clock cycle.
    input valid_instr,

    // Instruction details
    input is_L, // 1 for 'L' (left/decrease), 0 for 'R' (right/increase)
    input [15:0] steps, // Number of steps for the instruction

    // Output
    output reg [31:0] zero_count
);

    // Internal state register for the position. It holds values from 0 to 99.
    reg [6:0] pos;
    wire [6:0] next_pos;

    // Logic to calculate the next position using unsigned arithmetic
    wire [15:0] steps_mod_100 = steps % 100;
    assign next_pos = is_L ? (pos + 100 - steps_mod_100) % 100 : (pos + steps_mod_100) % 100;

    // Sequential logic for state updates
    always @(posedge clk) begin
        if (rst) begin
            // Reset state to initial value of 50
            pos <= 50;
            zero_count <= 0;
        end else if (valid_instr) begin
            // Update position register
            pos <= next_pos;

            // If the new position is 0, increment the counter
            if (next_pos == 0) begin
                zero_count <= zero_count + 1;
            end
        end
    end

endmodule