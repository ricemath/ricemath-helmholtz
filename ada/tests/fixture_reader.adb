with Ada.Strings.Fixed;
with Ada.Text_IO;

package body Fixture_Reader is

   function Where (Path : String; Line : Positive) return String
   is (Path & ":" & Ada.Strings.Fixed.Trim (Line'Image, Ada.Strings.Left));

   use type Ada.Containers.Count_Type;

   function Split (Text : String) return String_Vectors.Vector;

   function Split (Text : String) return String_Vectors.Vector is
      Result : String_Vectors.Vector;
      First  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = ASCII.HT then
            Result.Append (Text (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      Result.Append (Text (First .. Text'Last));
      return Result;
   end Split;

   function Read (Path : String) return Table is
      File       : Ada.Text_IO.File_Type;
      Result     : Table;
      Line_No    : Natural := 0;
      Has_Header : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Line_No := Line_No + 1;
         declare
            Text : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Text'Length > 0 and then Text (Text'First) = '#' then
               null;
            elsif not Has_Header then
               if Text'Length = 0 then
                  raise Fixture_Error
                    with "fixture " & Where (Path, Line_No) & ": empty header";
               end if;
               Result.Columns := Split (Text);
               Has_Header := True;
            else
               declare
                  Fields : constant String_Vectors.Vector := Split (Text);
               begin
                  if Fields.Length /= Result.Columns.Length then
                     raise Fixture_Error
                       with
                         "fixture "
                         & Where (Path, Line_No)
                         & ": got"
                         & Fields.Length'Image
                         & " fields, want"
                         & Result.Columns.Length'Image;
                  end if;
                  Result.Rows.Append (Fields);
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if not Has_Header then
         raise Fixture_Error with "fixture " & Path & ": missing header";
      end if;
      return Result;
   end Read;

   procedure Parse
     (Field : String; Value : out Long_Float; Absent : out Boolean) is
   begin
      Value := 0.0;
      Absent := Field = "-";
      if not Absent then
         Value := Long_Float'Value (Field);
      end if;
   exception
      when Constraint_Error =>
         raise Fixture_Error with "fixture number """ & Field & """";
   end Parse;

   function Within (Y, O, Scale, K, Eps : Long_Float) return Boolean
   is (if Scale = 0.0 then Y = O else abs (Y - O) <= K * Eps * Scale);

end Fixture_Reader;
