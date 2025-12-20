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

    // Internal state register for the position. It is a signed value.
    // The range of pos is -99 to 99, so 8 bits is sufficient.
    reg signed [7:0] pos;

    // Wires for calculating the next position.
    // A wider intermediate wire is used to prevent overflow during addition
    // before the modulo operation.
    wire signed [24:0] next_pos_intermediate;
    wire signed [7:0] next_pos;
    wire signed [16:0] signed_steps;

    // Logic to calculate the change in position
    assign signed_steps = is_L ? -$signed(steps) : $signed(steps);

    // Logic to calculate the next position
    assign next_pos_intermediate = pos + signed_steps;
    assign next_pos = next_pos_intermediate % 100;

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